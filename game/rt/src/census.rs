//! Who fills the memory: how many objects and arrays of each type are alive. Only in builds with the feature `census`; others count nothing.
#[cfg(feature = "census")]
mod counted {
    use std::sync::atomic::{AtomicI64, AtomicPtr, AtomicUsize, Ordering::*};
    const N: usize = 1 << 13;
    struct Slot {
        name: AtomicPtr<u8>,
        len: AtomicUsize,
        n: AtomicI64,
        bytes: AtomicI64,
        ever: AtomicI64,
    }
    static ALL: [Slot; N] =
        [const { Slot { name: AtomicPtr::new(std::ptr::null_mut()), len: AtomicUsize::new(0), n: AtomicI64::new(0), bytes: AtomicI64::new(0), ever: AtomicI64::new(0) } }; N];
    /// All that was asked of the memory manager, in pieces and bytes.
    pub static ASKED: [AtomicI64; 2] = [const { AtomicI64::new(0) }; 2];
    pub fn count(name: &'static str, n: i64, bytes: usize) {
        let p = name.as_ptr() as *mut u8;
        let mut i = (p as usize).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40;
        for _ in 0..N {
            i &= N - 1;
            let s = &ALL[i];
            let was = s.name.load(Acquire);
            if was == p || was.is_null() && s.name.compare_exchange(was, p, AcqRel, Acquire).map_or_else(|q| q == p, |_| true) {
                s.len.store(name.len(), Relaxed);
                s.n.fetch_add(n, Relaxed);
                s.bytes.fetch_add(n * bytes as i64, Relaxed);
                if n > 0 {
                    s.ever.fetch_add(n, Relaxed);
                }
                return;
            }
            i += 1;
        }
    }
    pub fn report(title: &str, most: usize) {
        let mut all: std::collections::HashMap<String, (i64, i64, i64)> = Default::default();
        for s in &ALL {
            let p = s.name.load(Acquire);
            if !p.is_null() {
                let name = unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(p, s.len.load(Relaxed))) };
                let e = all.entry(name.replace("game::", "").replace("rt::", "")).or_default();
                *e = (e.0 + s.n.load(Relaxed), e.1 + s.bytes.load(Relaxed), e.2 + s.ever.load(Relaxed));
            }
        }
        let mut v: Vec<_> = all.into_iter().filter(|e| e.1.0 != 0).collect();
        v.sort_by_key(|e| -e.1.1);
        println!("CENSUS {title}: {} MB in {} pieces asked for", ASKED[1].load(Relaxed) >> 20, ASKED[0].load(Relaxed));
        for (k, (n, b, ever)) in v.iter().take(most) {
            println!("CENSUS {:>9.1} MB {:>10} alive {:>12} ever  {}", *b as f64 / 1048576., n, ever, k);
        }
        // big ones are few: a hundred worlds or generators matter more than their size says
        for (k, (n, _, ever)) in v.iter().filter(|e| ["hp::world::World", "hp::gen_::Gen", "hp::gen_::Shared", "hp::chunk::Chunk", "hp::mesher::Mesher", "hp::town::Town", "hp::dungeon::Dungeon", "hp::place::Place", "hp::actor::Actor"].contains(&e.0.as_str())) {
            println!("CENSUS key {n:>7} alive {ever:>9} ever  {k}");
        }
    }
}
#[cfg(feature = "census")]
pub use counted::*;
#[cfg(not(feature = "census"))]
#[inline(always)]
pub fn count(_name: &'static str, _n: i64, _bytes: usize) {}
#[cfg(not(feature = "census"))]
pub fn report(_title: &str, _most: usize) {}
/// Where hands on an object of the class named in HP_HUNT are taken: the callers and how often.
#[cfg(feature = "census")]
pub mod hands {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    static CLASS: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("HP_HUNT").ok());
    static ALL: LazyLock<Mutex<HashMap<[usize; 14], usize>>> = LazyLock::new(Default::default);
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(skip: u32, n: u32, to: *mut usize, hash: *mut u32) -> u16;
    }
    #[inline]
    pub fn taken(class: &str) {
        if CLASS.as_deref() == Some(class) {
            let mut f = [0usize; 14];
            unsafe { RtlCaptureStackBackTrace(1, 14, f.as_mut_ptr(), std::ptr::null_mut()) };
            *ALL.lock().unwrap().entry(f).or_default() += 1
        }
    }
    pub fn report(most: usize) {
        let mut v: Vec<_> = ALL.lock().unwrap().drain().collect();
        v.sort_by_key(|e| e.1);
        println!("hunt: {} ways", v.len());
        for (f, n) in v.iter().take_while(|e| e.1 <= most) {
            let names: Vec<String> = f.iter().filter(|a| **a != 0).map(|a| super::NAMES.get().and_then(|q| q(*a - 1)).unwrap_or_default()).filter(|s| !s.contains("rt::shared::") && !s.contains("core::ops")).take(6).collect();
            println!("hunt {n}: {}", names.join(" < "))
        }
    }
}
/// How to name an address of the program, once somebody has told.
#[cfg(feature = "census")]
pub static NAMES: std::sync::OnceLock<fn(usize) -> Option<String>> = std::sync::OnceLock::new();
