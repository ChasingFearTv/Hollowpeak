//! Finds out where the time goes: with HP_PROF=<from>,<seconds> (and HP_PROF_MAIN=1 for the main thread alone) the program looks at all its threads a few hundred times a second
//! and prints the lines and functions they were seen in most. Only for working on the game.
use std::collections::HashMap;
use std::ffi::c_void;
type H = *mut c_void;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> H;
    fn Thread32First(h: H, e: *mut Entry) -> i32;
    fn Thread32Next(h: H, e: *mut Entry) -> i32;
    fn OpenThread(access: u32, inherit: i32, id: u32) -> H;
    fn SuspendThread(h: H) -> u32;
    fn ResumeThread(h: H) -> u32;
    fn GetThreadContext(h: H, c: *mut c_void) -> i32;
    fn GetThreadTimes(h: H, a: *mut u64, b: *mut u64, k: *mut u64, u: *mut u64) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn GetCurrentProcess() -> H;
    fn GetCurrentThreadId() -> u32;
    fn RtlLookupFunctionEntry(at: u64, base: *mut u64, t: *mut c_void) -> *mut c_void;
    fn RtlVirtualUnwind(kind: u32, base: u64, at: u64, f: *mut c_void, c: *mut c_void, d: *mut *mut c_void, frame: *mut u64, p: *mut c_void) -> *mut c_void;
}
#[link(name = "dbghelp")]
unsafe extern "system" {
    fn SymInitialize(h: H, path: *const u8, all: i32) -> i32;
    fn SymSetOptions(o: u32) -> u32;
    fn SymFromAddr(h: H, at: u64, off: *mut u64, s: *mut Sym) -> i32;
    fn SymGetLineFromAddr64(h: H, at: u64, off: *mut u32, l: *mut Line) -> i32;
}
#[repr(C)]
#[derive(Default)]
struct Entry {
    size: u32,
    usage: u32,
    thread: u32,
    owner: u32,
    a: i32,
    b: i32,
    c: u32,
}
#[repr(C)]
struct Sym {
    size: u32,
    kind: u32,
    r: [u64; 2],
    index: u32,
    n: u32,
    base: u64,
    flags: u32,
    pad: u32,
    value: u64,
    at: u64,
    reg: u32,
    scope: u32,
    tag: u32,
    len: u32,
    max: u32,
    name: [u8; 1024],
}
#[repr(C)]
struct Line {
    size: u32,
    key: usize,
    n: u32,
    file: *const u8,
    at: u64,
}
#[repr(C, align(16))]
struct Context([u8; 1232]);
const RSP: usize = 0x98;
const RIP: usize = 0xf8;
const DEEP: usize = 24;

pub fn begin() {
    let Ok(v) = std::env::var("HP_PROF") else { return };
    let (from, long) = v.split_once(',').map_or((0., 5.), |(a, b)| (a.parse().unwrap(), b.parse().unwrap()));
    let only = if std::env::var("HP_PROF_MAIN").is_ok() { unsafe { GetCurrentThreadId() } } else { 0 };
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs_f64(from));
        let end = std::time::Instant::now() + std::time::Duration::from_secs_f64(long);
        let mut seen: HashMap<Vec<u64>, u32> = HashMap::new();
        let mut busy: HashMap<u32, u64> = HashMap::new();
        while std::time::Instant::now() < end {
            unsafe { look(&mut seen, &mut busy, only) }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        unsafe { tell(&seen) }
    });
}
unsafe fn look(seen: &mut HashMap<Vec<u64>, u32>, busy: &mut HashMap<u32, u64>, only: u32) {
    unsafe {
        let mut l = vec![];
        if only != 0 {
            l.push(only)
        } else {
            let s = CreateToolhelp32Snapshot(4, 0);
            let mut e = Entry { size: 28, ..Default::default() };
            let mut on = Thread32First(s, &mut e);
            while on != 0 {
                if e.owner == std::process::id() && e.thread != GetCurrentThreadId() {
                    l.push(e.thread)
                }
                on = Thread32Next(s, &mut e)
            }
            CloseHandle(s);
        }
        for id in l {
            let h = OpenThread(0x4a, 0, id);
            if h.is_null() {
                continue;
            }
            let (mut a, mut b, mut k, mut u) = (0, 0, 0, 0);
            GetThreadTimes(h, &mut a, &mut b, &mut k, &mut u);
            // only threads that have worked since the last look
            if busy.insert(id, k + u).is_some_and(|w| w != k + u) && SuspendThread(h) != u32::MAX {
                let mut c = Context([0; 1232]);
                c.0[0x30..0x34].copy_from_slice(&0x10000bu32.to_le_bytes());
                let mut at = [0u64; DEEP];
                let mut n = 0;
                if GetThreadContext(h, c.0.as_mut_ptr() as _) != 0 {
                    while n < DEEP {
                        let ip = u64::from_le_bytes(c.0[RIP..RIP + 8].try_into().unwrap());
                        if ip == 0 {
                            break;
                        }
                        at[n] = ip;
                        n += 1;
                        let mut base = 0;
                        let f = RtlLookupFunctionEntry(ip, &mut base, std::ptr::null_mut());
                        if f.is_null() {
                            let sp = u64::from_le_bytes(c.0[RSP..RSP + 8].try_into().unwrap());
                            if n > 1 || sp == 0 {
                                break;
                            }
                            let to = *(sp as *const u64);
                            c.0[RIP..RIP + 8].copy_from_slice(&to.to_le_bytes());
                            c.0[RSP..RSP + 8].copy_from_slice(&(sp + 8).to_le_bytes());
                            continue;
                        }
                        let (mut d, mut frame) = (std::ptr::null_mut(), 0);
                        RtlVirtualUnwind(0, base, ip, f, c.0.as_mut_ptr() as _, &mut d, &mut frame, std::ptr::null_mut());
                    }
                }
                ResumeThread(h);
                *seen.entry(at[..n].to_vec()).or_default() += 1;
            }
            CloseHandle(h);
        }
    }
}
unsafe fn tell(seen: &HashMap<Vec<u64>, u32>) {
    let p = unsafe { GetCurrentProcess() };
    unsafe {
        SymSetOptions(0x16);
        let dir = std::env::current_exe().unwrap().parent().unwrap().to_string_lossy().into_owned() + "\0";
        SymInitialize(p, dir.as_ptr(), 1);
    }
    let mut known: HashMap<u64, (String, String)> = HashMap::new();
    let mut name = |at: u64| -> (String, String) {
        known
            .entry(at)
            .or_insert_with(|| unsafe {
                let mut s: Sym = std::mem::zeroed();
                (s.size, s.max) = (88, 1000);
                let mut off = 0;
                let f = if SymFromAddr(p, at, &mut off, &mut s) != 0 { std::ffi::CStr::from_ptr(s.name.as_ptr() as _).to_string_lossy().into_owned() } else { format!("{at:x}") };
                let mut l = Line { size: 40, key: 0, n: 0, file: std::ptr::null(), at: 0 };
                let mut o = 0;
                let w = if SymGetLineFromAddr64(p, at, &mut o, &mut l) != 0 {
                    let q = std::ffi::CStr::from_ptr(l.file as _).to_string_lossy().into_owned();
                    format!("{}:{}", q.rsplit(['\\', '/']).take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("/"), l.n)
                } else {
                    String::new()
                };
                (f, w)
            })
            .clone()
    };
    let all: u32 = seen.values().sum();
    let (mut own, mut lines, mut with, mut ours) = (HashMap::<String, u32>::new(), HashMap::<String, u32>::new(), HashMap::<String, u32>::new(), HashMap::<String, u32>::new());
    for (s, n) in seen {
        let l: Vec<_> = s.iter().map(|a| name(*a)).collect();
        if let Some(f) = l.first() {
            *own.entry(f.0.clone()).or_default() += n;
            *lines.entry(format!("{} {}", f.1, f.0)).or_default() += n;
        }
        if let Some(f) = l.iter().find(|f| f.0.contains("game::")) {
            *ours.entry(format!("{} {}", f.1, f.0)).or_default() += n;
        }
        if std::env::var_os("HP_STACKS").is_some() {
            println!("{n} x {}", l.iter().filter(|f| f.0.contains("game::") || f.0.contains("rt::")).map(|f| format!("{} {}", f.1, &f.0[..f.0.len().min(60)])).collect::<Vec<_>>().join("\n      "))
        }
        let mut u: Vec<&String> = l.iter().map(|f| &f.0).collect();
        u.sort();
        u.dedup();
        u.into_iter().for_each(|f| *with.entry(f.clone()).or_default() += n);
    }
    println!("---- {all} looks");
    for (t, m) in [("functions", own), ("lines", lines), ("lines of the game", ours), ("with all they call", with)] {
        println!("-- {t}");
        let mut l: Vec<_> = m.into_iter().collect();
        l.sort_by_key(|x| std::cmp::Reverse(x.1));
        for (f, n) in l.iter().take(28) {
            println!("{:5.1}% {}", *n as f64 * 100. / all.max(1) as f64, &f[..f.len().min(150)])
        }
    }
    println!("---- end");
}

/// The name of what lies at an address of the program itself.
#[cfg(feature = "census")]
pub fn name_of(at: usize) -> Option<String> {
    unsafe {
        static ONCE: std::sync::Once = std::sync::Once::new();
        let p = GetCurrentProcess();
        ONCE.call_once(|| {
            SymSetOptions(0x16);
            let dir = std::env::current_exe().unwrap().parent().unwrap().to_string_lossy().into_owned() + "\0";
            SymInitialize(p, dir.as_ptr(), 1);
        });
        let here = name_of as usize;
        if at < here - (64 << 20) || at > here + (64 << 20) {
            return None;
        }
        let mut s: Sym = std::mem::zeroed();
        (s.size, s.max) = (88, 1000);
        let mut off = 0;
        (SymFromAddr(p, at as u64, &mut off, &mut s) != 0).then(|| format!("<{}+{off:x}>", std::ffi::CStr::from_ptr(s.name.as_ptr() as _).to_string_lossy()))
    }
}
