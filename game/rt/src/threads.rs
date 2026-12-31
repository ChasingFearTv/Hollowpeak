//! Work beside the main thread.
use crate::ex::{Ex, Kind, attempt};
use crate::{List, Var};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering::*};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Something with a lock, for `synchronized`. The same thread may come in again.
#[derive(Default)]
pub struct Monitor {
    owner: AtomicUsize,
    deep: Var<u32>,
    m: Mutex<bool>,
    free: Condvar,
}
fn me() -> usize {
    thread_local!(static ID: u8 = const { 0 });
    ID.with(|i| i as *const u8 as usize)
}
impl Monitor {
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R {
        let _g = self.enter();
        f()
    }
    pub fn enter(&self) -> Inside<'_> {
        if self.owner.load(Acquire) != me() {
            let mut busy = self.m.lock().unwrap_or_else(|e| e.into_inner());
            while *busy {
                busy = self.free.wait(busy).unwrap_or_else(|e| e.into_inner());
            }
            *busy = true;
            drop(busy);
            self.owner.store(me(), Release);
        }
        self.deep.add(1);
        Inside(self)
    }
}
pub struct Inside<'a>(&'a Monitor);
impl Drop for Inside<'_> {
    fn drop(&mut self) {
        self.0.deep.sub(1);
        if self.0.deep.get() == 0 {
            self.0.owner.store(0, Release);
            *self.0.m.lock().unwrap_or_else(|e| e.into_inner()) = false;
            self.0.free.notify_one();
        }
    }
}

/// 0..n on all processors, one number after the other to whoever is free. A failure ends it and goes on to the caller.
pub fn parallel(n: i32, f: impl Fn(i32)) {
    struct Shared<F>(F);
    unsafe impl<F> Sync for Shared<F> {}
    let f = Shared(f);
    let next = AtomicI64::new(0);
    let bad: Mutex<Option<Ex>> = Mutex::new(None);
    let work = || {
        let f = &f;
        loop {
            let i = next.fetch_add(1, Relaxed);
            if i >= n as i64 {
                break;
            }
            if let Err(e) = attempt(|| (f.0)(i as i32)) {
                next.store(n as i64, Relaxed);
                bad.lock().unwrap().get_or_insert(e);
            }
        }
    };
    let k = std::thread::available_parallelism().map_or(4, |k| k.get()).min(n.max(1) as usize);
    std::thread::scope(|s| {
        for _ in 1..k {
            s.spawn(work);
        }
        work();
    });
    if let Some(e) = bad.into_inner().unwrap() {
        e.throw()
    }
}
/// The same for each of a list, with the results in its order.
pub fn parallel_map<T: Clone + 'static, R: Clone + 'static>(l: &List<T>, f: impl Fn(&T) -> R) -> List<R> {
    let l = l.to_vec();
    let o: Vec<Mutex<Option<R>>> = l.iter().map(|_| Mutex::new(None)).collect();
    struct Both<'a, T, R>(&'a [T], &'a [Mutex<Option<R>>]);
    unsafe impl<T, R> Sync for Both<'_, T, R> {}
    let b = Both(&l, &o);
    parallel(l.len() as i32, |i| {
        let b = &b;
        *b.1[i as usize].lock().unwrap() = Some(f(&b.0[i as usize]))
    });
    List::from_vec(o.into_iter().map(|r| r.into_inner().unwrap().unwrap()).collect())
}

struct Carry<T>(T);
unsafe impl<T> Send for Carry<T> {}
impl<T> Carry<T> {
    fn get(self) -> T {
        self.0
    }
}
struct TaskIn<T> {
    done: Mutex<Option<Result<T, Ex>>>,
    ready: Condvar,
}
/// A result that is still being made: FutureTask and CompletableFuture.
pub struct Task<T>(Option<Arc<TaskIn<T>>>);
unsafe impl<T> Send for Task<T> {}
unsafe impl<T> Sync for Task<T> {}
impl<T> Clone for Task<T> {
    fn clone(&self) -> Self {
        Task(self.0.clone())
    }
}
impl<T> Default for Task<T> {
    fn default() -> Self {
        Task(None)
    }
}
impl<T> PartialEq for Task<T> {
    fn eq(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl<T> crate::list::Null for Task<T> {
    type Or = Task<T>;
    fn some(self) -> Self {
        self
    }
    fn none() -> Self {
        Task(None)
    }
}
impl<T: Clone + 'static> Task<T> {
    pub const NULL: Task<T> = Task(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    /// Begins at once, on a thread of its own.
    pub fn start(name: &str, f: impl FnOnce() -> T + 'static) -> Task<T> {
        let t = Task(Some(Arc::new(TaskIn { done: Mutex::new(None), ready: Condvar::new() })));
        let (q, f) = (t.clone(), Carry(f));
        spawn(name, move || {
            let f = f.get();
            let r = attempt(f);
            let q = q.0.as_ref().unwrap();
            *q.done.lock().unwrap() = Some(r);
            q.ready.notify_all();
        });
        t
    }
    fn of(&self) -> &TaskIn<T> {
        self.0.as_ref().map_or_else(|| crate::shared::null(), |t| t)
    }
    pub fn is_done(&self) -> bool {
        self.of().done.lock().unwrap().is_some()
    }
    /// Waits for it. What it failed with comes as the cause of another failure.
    pub fn get(&self) -> T {
        let t = self.of();
        let mut d = t.done.lock().unwrap();
        while d.is_none() {
            d = t.ready.wait(d).unwrap();
        }
        let r = d.as_ref().unwrap().clone();
        drop(d);
        r.unwrap_or_else(|e| Ex::caused(Kind::Runtime, &e).throw())
    }
    /// What is there, or this.
    pub fn get_now(&self, or: T) -> T {
        if self.is_done() { self.get() } else { or }
    }
}
/// A thread that ends with the program.
pub fn spawn(name: &str, f: impl FnOnce() + 'static) -> Thread {
    let f = Carry(f);
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    let h = std::thread::Builder::new()
        .name(name.into())
        .stack_size(16 << 20)
        .spawn(move || {
            STOP.with(|q| q.set(Some(s)));
            let f = f.get();
            if let Err(e) = attempt(f) {
                eprintln!("{}: {}", std::thread::current().name().unwrap_or("?"), e.trace())
            }
        })
        .unwrap_or_else(|e| crate::fail(Kind::Error, &e.to_string()));
    Thread(Some(Arc::new(ThreadIn { h: Mutex::new(Some(h)), stop })))
}
thread_local!(static STOP: Var<Option<Arc<AtomicBool>>> = const { Var::new(None) });
struct ThreadIn {
    h: Mutex<Option<std::thread::JoinHandle<()>>>,
    stop: Arc<AtomicBool>,
}
#[derive(Clone, Default)]
pub struct Thread(Option<Arc<ThreadIn>>);
impl Thread {
    pub const NULL: Thread = Thread(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    /// Asks it to end.
    pub fn interrupt(&self) {
        if let Some(t) = &self.0 {
            t.stop.store(true, Relaxed);
            if let Some(h) = &*t.h.lock().unwrap() {
                h.thread().unpark()
            }
        }
    }
    pub fn is_alive(&self) -> bool {
        self.0.as_ref().is_some_and(|t| t.h.lock().unwrap().as_ref().is_some_and(|h| !h.is_finished()))
    }
    /// Waits for its end, at most this long.
    pub fn join(&self, ms: i64) {
        let until = Instant::now() + Duration::from_millis(if ms <= 0 { u32::MAX as u64 } else { ms as u64 });
        while self.is_alive() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1))
        }
    }
}
pub fn interrupted() -> bool {
    STOP.with(|s| s.peek().as_ref().is_some_and(|s| s.load(Relaxed)))
}
/// Fails when somebody asks this thread to end meanwhile.
pub fn sleep(ms: i64) {
    let until = Instant::now() + Duration::from_millis(ms.max(0) as u64);
    loop {
        if interrupted() {
            STOP.with(|s| s.peek().as_ref().unwrap().store(false, Relaxed));
            crate::fail(Kind::Interrupted, "sleep interrupted")
        }
        let now = Instant::now();
        if now >= until {
            return;
        }
        std::thread::park_timeout(until - now)
    }
}
/// Nanoseconds since some time in the past.
pub fn nano_time() -> i64 {
    static FROM: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    FROM.get_or_init(Instant::now).elapsed().as_nanos() as i64 + 1
}
/// Milliseconds since 1970.
pub fn current_time_millis() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
/// Counts down to 0, and others wait for it.
#[derive(Clone, Default)]
pub struct Latch(Arc<(Mutex<i32>, Condvar)>);
impl Latch {
    pub fn new(n: i32) -> Latch {
        Latch(Arc::new((Mutex::new(n), Condvar::new())))
    }
    pub fn count_down(&self) {
        *self.0.0.lock().unwrap() -= 1;
        self.0.1.notify_all()
    }
    pub fn get_count(&self) -> i64 {
        (*self.0.0.lock().unwrap()).max(0) as i64
    }
    pub fn wait(&self) {
        let mut n = self.0.0.lock().unwrap();
        while *n > 0 {
            n = self.0.1.wait(n).unwrap()
        }
    }
    pub fn wait_for(&self, ms: i64) -> bool {
        let n = self.0.0.lock().unwrap();
        *self.0.1.wait_timeout_while(n, Duration::from_millis(ms.max(0) as u64), |n| *n > 0).unwrap().0 <= 0
    }
}
