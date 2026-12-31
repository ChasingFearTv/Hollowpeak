//! Memory for small things. The game makes and drops millions of little objects and arrays, as it did when Java kept them: every thread therefore has some of
//! each size at hand and only now and then asks the others or Windows. Large ones come from Windows as always.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, UnsafeCell};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::*};

const KINDS: usize = 32;
const LARGEST: usize = 2048;
/// How much is taken from Windows at once.
const PIECE: usize = 1 << 18;

/// Which size serves this many bytes: steps of 16 to 256, of 64 to 1024, of 256 to 2048.
#[inline]
const fn kind(n: usize) -> usize {
    if n <= 256 {
        n.saturating_sub(1) >> 4
    } else if n <= 1024 {
        16 + ((n - 257) >> 6)
    } else {
        28 + ((n - 1025) >> 8)
    }
}
const fn size(k: usize) -> usize {
    if k < 16 {
        (k + 1) << 4
    } else if k < 28 {
        256 + ((k - 15) << 6)
    } else {
        1024 + ((k - 27) << 8)
    }
}
/// So many of a size change hands at once.
const fn many(k: usize) -> u32 {
    let n = 16384 / size(k);
    if n > 128 { 128 } else { n as u32 }
}

/// Bytes in large pieces, and in the pieces that hold the small ones.
static TAKEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// How much memory the game itself has, without the graphics driver and what it keeps for us.
pub fn taken() -> usize {
    TAKEN.load(Relaxed)
}

/// Bytes in the pieces for small things alone, and in large arrays.
static SMALL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ARRAYS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// What Java counted as its own: the objects and arrays of the game. The large tables of the ground and the renderer, which are libraries in both
/// versions, and buffers for the graphics card are not in it. All of that is in `taken`.
pub fn objects() -> usize {
    SMALL.load(Relaxed) + ARRAYS.load(Relaxed)
}
/// An array of so many bytes came or went.
#[inline]
pub fn array(bytes: usize, more: bool) {
    if bytes > LARGEST {
        if more { ARRAYS.fetch_add(bytes, Relaxed) } else { ARRAYS.fetch_sub(bytes, Relaxed) };
    }
}

/// What lies in a free place: the next one, and in the first of a bundle the next bundle.
struct Free {
    next: *mut Free,
    bundle: *mut Free,
}
/// Bundles that no thread has at hand, and the rest of the last piece from Windows.
struct Shelf {
    busy: AtomicBool,
    v: UnsafeCell<(*mut Free, *mut u8, usize)>,
}
unsafe impl Sync for Shelf {}
static SHELVES: [Shelf; KINDS] = [const { Shelf { busy: AtomicBool::new(false), v: UnsafeCell::new((null_mut(), null_mut(), 0)) } }; KINDS];
impl Shelf {
    fn with<R>(&self, f: impl FnOnce(&mut (*mut Free, *mut u8, usize)) -> R) -> R {
        let mut n = 0;
        while self.busy.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
            n += 1;
            if n > 100 { std::thread::yield_now() } else { std::hint::spin_loop() }
        }
        let r = f(unsafe { &mut *self.v.get() });
        self.busy.store(false, Release);
        r
    }
    fn give(&self, b: *mut Free) {
        self.with(|v| unsafe {
            (*b).bundle = v.0;
            v.0 = b;
        })
    }
    /// A bundle, or null when Windows has nothing left.
    fn take(&self, k: usize) -> *mut Free {
        self.with(|v| unsafe {
            if !v.0.is_null() {
                let b = v.0;
                v.0 = (*b).bundle;
                return b;
            }
            let (one, n) = (size(k), many(k) as usize);
            if v.2 < one * n {
                // what is left over is smaller than a bundle and stays unused
                let p = System.alloc(Layout::from_size_align_unchecked(PIECE, 16));
                if p.is_null() {
                    return null_mut();
                }
                TAKEN.fetch_add(PIECE, Relaxed);
                SMALL.fetch_add(PIECE, Relaxed);
                (v.1, v.2) = (p, PIECE);
            }
            let first = v.1 as *mut Free;
            for i in 0..n {
                let at = v.1.add(i * one) as *mut Free;
                (*at).next = if i + 1 < n { v.1.add((i + 1) * one) as *mut Free } else { null_mut() };
            }
            v.1 = v.1.add(one * n);
            v.2 -= one * n;
            first
        })
    }
}

/// What a thread has at hand of a size: those in use and one full bundle.
struct Hand {
    first: Cell<*mut Free>,
    n: Cell<u32>,
    full: Cell<*mut Free>,
}
struct Hands([Hand; KINDS]);
struct End;
const NEW: u8 = 0;
const OPEN: u8 = 1;
const OVER: u8 = 2;
thread_local! {
    static HANDS: Hands = const { Hands([const { Hand { first: Cell::new(null_mut()), n: Cell::new(0), full: Cell::new(null_mut()) } }; KINDS]) };
    static STATE: AtomicU8 = const { AtomicU8::new(NEW) };
    static END: End = const { End };
}
impl Drop for End {
    /// The thread ends: others may have what it had.
    fn drop(&mut self) {
        STATE.with(|s| s.store(OVER, Relaxed));
        HANDS.with(|h| {
            for (k, h) in h.0.iter().enumerate() {
                for b in [h.first.replace(null_mut()), h.full.replace(null_mut())] {
                    if !b.is_null() {
                        SHELVES[k].give(b)
                    }
                }
                h.n.set(0);
            }
        });
    }
}
#[cold]
#[inline(never)]
fn began() {
    STATE.with(|s| s.store(OPEN, Relaxed));
    let _ = END.try_with(|_| {});
}

pub struct Heap;
impl Heap {
    #[inline]
    fn get(k: usize) -> *mut u8 {
        HANDS.with(|h| unsafe {
            let h = &h.0[k];
            let b = h.first.get();
            if !b.is_null() {
                h.first.set((*b).next);
                h.n.set(h.n.get().wrapping_sub(1));
                return b as *mut u8;
            }
            Heap::fetch(h, k)
        })
    }
    #[cold]
    #[inline(never)]
    unsafe fn fetch(h: &Hand, k: usize) -> *mut u8 {
        STATE.with(|s| if s.load(Relaxed) == NEW { began() });
        let mut b = h.full.replace(null_mut());
        if b.is_null() {
            b = SHELVES[k].take(k);
            if b.is_null() {
                return null_mut();
            }
        }
        // bundles of threads that ended may be shorter: the number only says when to pass on
        h.first.set(unsafe { (*b).next });
        h.n.set(many(k) - 1);
        b as *mut u8
    }
    #[inline]
    fn put(k: usize, p: *mut u8) {
        HANDS.with(|h| unsafe {
            let h = &h.0[k];
            let p = p as *mut Free;
            (*p).next = h.first.get();
            h.first.set(p);
            let n = h.n.get().wrapping_add(1);
            h.n.set(n);
            if n >= many(k) {
                Heap::pass(h, k)
            }
        })
    }
    #[cold]
    #[inline(never)]
    fn pass(h: &Hand, k: usize) {
        STATE.with(|s| if s.load(Relaxed) == NEW { began() });
        let b = h.first.replace(null_mut());
        h.n.set(0);
        let over = STATE.with(|s| s.load(Relaxed)) == OVER;
        let old = if over { b } else { h.full.replace(b) };
        if !old.is_null() {
            SHELVES[k].give(old)
        }
    }
}
#[inline(always)]
fn asked(_n: i64, _bytes: usize) {
    #[cfg(feature = "census")]
    {
        crate::census::ASKED[0].fetch_add(_n, Relaxed);
        crate::census::ASKED[1].fetch_add(_n * _bytes as i64, Relaxed);
    }
}
#[inline]
fn small(l: &Layout) -> bool {
    l.size() <= LARGEST && l.align() <= 16
}
unsafe impl GlobalAlloc for Heap {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        asked(1, l.size());
        if small(&l) { Heap::get(kind(l.size())) } else { TAKEN.fetch_add(l.size(), Relaxed); unsafe { System.alloc(l) } }
    }
    #[inline]
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        asked(-1, l.size());
        if small(&l) { Heap::put(kind(l.size()), p) } else { TAKEN.fetch_sub(l.size(), Relaxed); unsafe { System.dealloc(p, l) } }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        unsafe {
            if !small(&l) {
                asked(1, l.size());
                TAKEN.fetch_add(l.size(), Relaxed);
                return System.alloc_zeroed(l);
            }
            let p = self.alloc(l);
            if !p.is_null() {
                p.write_bytes(0, l.size())
            }
            p
        }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        unsafe {
            let new = Layout::from_size_align_unchecked(n, l.align());
            match (small(&l), small(&new)) {
                (false, false) => {
                    asked(-1, l.size());
                    asked(1, n);
                    TAKEN.fetch_add(n, Relaxed);
                    TAKEN.fetch_sub(l.size(), Relaxed);
                    System.realloc(p, l, n)
                }
                (true, true) if kind(l.size()) == kind(n) => {
                    asked(-1, l.size());
                    asked(1, n);
                    p
                }
                _ => {
                    let q = self.alloc(new);
                    if !q.is_null() {
                        std::ptr::copy_nonoverlapping(p, q, l.size().min(n));
                        self.dealloc(p, l)
                    }
                    q
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes() {
        for n in 1..=LARGEST {
            let k = kind(n);
            assert!(k < KINDS && size(k) >= n && (k == 0 || size(k - 1) < n), "{n}");
            assert!(size(k) % 16 == 0 && size(k) * many(k) as usize <= PIECE);
        }
    }
    /// Many threads make, grow, hand over and drop pieces; nobody may write into those of others.
    #[test]
    fn many_threads() {
        let (to, from) = std::sync::mpsc::channel::<(usize, Layout, u8)>();
        let from = std::sync::Mutex::new(from);
        std::thread::scope(|s| {
            for t in 0..8u64 {
                let (to, from) = (to.clone(), &from);
                s.spawn(move || unsafe {
                    let (mut r, mut own) = (t * 7919 + 1, vec![]);
                    let mut next = || {
                        r ^= r << 13;
                        r ^= r >> 7;
                        r ^= r << 17;
                        r as usize
                    };
                    let look = |p: *mut u8, l: Layout, m: u8| assert!((0..l.size()).all(|i| *p.add(i) == m));
                    for i in 0..200_000usize {
                        let l = Layout::from_size_align(1 + next() % if i % 16 == 0 { 5000 } else { 300 }, 16).unwrap();
                        let m = (t as u8) << 5 | (i as u8 & 31);
                        let p = if i % 5 == 0 { Heap.alloc_zeroed(l) } else { Heap.alloc(l) };
                        assert!(p as usize % 16 == 0 && !p.is_null());
                        if i % 5 == 0 {
                            look(p, l, 0)
                        }
                        p.write_bytes(m, l.size());
                        own.push((p as usize, l, m));
                        if own.len() > 500 {
                            let (p, l, m) = own.swap_remove(next() % 500);
                            look(p as _, l, m);
                            match i % 3 {
                                0 => to.send((p, l, m)).unwrap(),
                                1 => Heap.dealloc(p as _, l),
                                _ => {
                                    let n = 1 + next() % 3000;
                                    let q = Heap.realloc(p as _, l, n);
                                    look(q, Layout::from_size_align(n.min(l.size()), 16).unwrap(), m);
                                    q.write_bytes(m, n);
                                    own.push((q as usize, Layout::from_size_align(n, 16).unwrap(), m))
                                }
                            }
                            if let Ok((p, l, m)) = from.lock().unwrap().try_recv() {
                                look(p as _, l, m);
                                Heap.dealloc(p as _, l)
                            }
                        }
                    }
                    for (p, l, m) in own {
                        look(p as _, l, m);
                        Heap.dealloc(p as _, l)
                    }
                });
            }
        });
    }
}
