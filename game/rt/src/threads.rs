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
    f: crate::Fun<dyn Fn() -> T>,
    begun: AtomicBool,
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
    pub fn start(name: &str, f: crate::Fun<dyn Fn() -> T>) -> Task<T> {
        let t = Task::of(f);
        let q = t.clone();
        spawn(name, move || q.run());
        t
    }
    /// One that waits for `run`.
    pub fn of(f: crate::Fun<dyn Fn() -> T>) -> Task<T> {
        Task(Some(Arc::new(TaskIn { done: Mutex::new(None), ready: Condvar::new(), f, begun: AtomicBool::new(false) })))
    }
    /// Does it here, unless somebody else has begun already.
    pub fn run(&self) {
        let q = self.inside();
        if q.begun.swap(true, AcqRel) {
            return;
        }
        let r = attempt(|| (q.f)());
        *q.done.lock().unwrap() = Some(r);
        q.ready.notify_all();
    }
    fn inside(&self) -> &TaskIn<T> {
        self.0.as_ref().map_or_else(|| crate::shared::null(), |t| t)
    }
    pub fn is_done(&self) -> bool {
        self.inside().done.lock().unwrap().is_some()
    }
    /// Waits for it. What it failed with comes as the cause of another failure.
    pub fn get(&self) -> T {
        let t = self.inside();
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
/// Begins this on a thread of its own, which ends with the program.
pub fn spawn(name: &str, f: impl FnOnce() + 'static) -> Thread {
    let f = Mutex::new(Some(Carry(f)));
    let t = Thread::new(
        crate::fun!(move || {
            let f = f.lock().unwrap().take();
            if let Some(f) = f {
                f.get()()
            }
        }),
        &crate::Str::from(name),
    );
    t.start();
    t
}
struct ThreadIn {
    name: crate::Str,
    f: Mutex<Option<crate::Fun<dyn Fn()>>>,
    h: Mutex<Option<std::thread::JoinHandle<()>>>,
    who: Mutex<Option<std::thread::Thread>>,
    stop: AtomicBool,
    calm: AtomicBool,
}
unsafe impl Send for ThreadIn {}
unsafe impl Sync for ThreadIn {}
thread_local!(static HERE: Var<Option<Thread>> = const { Var::new(None) });
#[derive(Clone, Default)]
pub struct Thread(Option<Arc<ThreadIn>>);
impl PartialEq for Thread {
    fn eq(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl Thread {
    pub const NULL: Thread = Thread(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    /// One that waits for `start`.
    pub fn new(f: crate::Fun<dyn Fn()>, name: &crate::Str) -> Thread {
        Thread(Some(Arc::new(ThreadIn { name: name.clone(), f: Mutex::new(Some(f)), h: Mutex::new(None), who: Mutex::new(None), stop: AtomicBool::new(false), calm: AtomicBool::new(false) })))
    }
    pub fn start(&self) {
        let t = self.of();
        let f = Carry(t.f.lock().unwrap().take().unwrap_or_else(|| crate::fail(Kind::IllegalState, "started twice")));
        let me = self.clone();
        let h = std::thread::Builder::new()
            .name(t.name.as_str().into())
            .stack_size(16 << 20)
            .spawn(move || {
                let f = f.get();
                if me.of().calm.load(Relaxed) {
                    lower()
                }
                HERE.with(|h| h.set(Some(me)));
                if let Err(e) = attempt(|| f()) {
                    eprintln!("{}: {}", std::thread::current().name().unwrap_or("?"), e.trace())
                }
            })
            .unwrap_or_else(|e| crate::fail(Kind::Error, &e.to_string()));
        *t.who.lock().unwrap() = Some(h.thread().clone());
        *t.h.lock().unwrap() = Some(h);
    }
    /// The thread that asks.
    pub fn current() -> Thread {
        HERE.with(|h| {
            if h.peek().is_none() {
                let n = std::thread::current();
                let t = Thread::new(crate::Fun::NULL, &crate::Str::from(n.name().unwrap_or("thread")));
                *t.of().who.lock().unwrap() = Some(n);
                h.set(Some(t))
            }
            h.peek().clone().unwrap()
        })
    }
    fn of(&self) -> &ThreadIn {
        self.0.as_ref().map_or_else(|| crate::shared::null(), |t| t)
    }
    pub fn get_name(&self) -> crate::Str {
        self.of().name.clone()
    }
    /// Below 5 it only works when others leave time for it.
    pub fn set_priority(&self, p: i32) {
        self.of().calm.store(p < 5, Relaxed)
    }
    /// Asks it to end.
    pub fn interrupt(&self) {
        let t = self.of();
        t.stop.store(true, Relaxed);
        if let Some(w) = &*t.who.lock().unwrap() {
            w.unpark()
        }
    }
    pub fn is_interrupted(&self) -> bool {
        self.of().stop.load(Relaxed)
    }
    pub fn is_alive(&self) -> bool {
        self.of().h.lock().unwrap().as_ref().is_some_and(|h| !h.is_finished())
    }
    /// Waits for its end, at most this long; 0 is for ever.
    pub fn join(&self, ms: i64) {
        let until = Instant::now() + Duration::from_millis(if ms <= 0 { u32::MAX as u64 } else { ms as u64 });
        while self.is_alive() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1))
        }
    }
}
#[cfg(windows)]
fn lower() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(h: isize, p: i32) -> i32;
    }
    unsafe {
        SetThreadPriority(GetCurrentThread(), -1);
    }
}
#[cfg(not(windows))]
fn lower() {}
pub fn interrupted() -> bool {
    HERE.with(|h| h.peek().as_ref().is_some_and(|t| t.is_interrupted()))
}
/// Fails when somebody asks this thread to end meanwhile.
pub fn sleep(ms: i64) {
    let until = Instant::now() + Duration::from_millis(ms.max(0) as u64);
    loop {
        if interrupted() {
            Thread::current().of().stop.store(false, Relaxed);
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

/// Lets only so many in at a time.
#[derive(Clone, Default)]
pub struct Sema(Arc<(Mutex<i32>, Condvar)>);
impl Sema {
    pub fn new(n: i32) -> Sema {
        Sema(Arc::new((Mutex::new(n), Condvar::new())))
    }
    pub fn acquire(&self) {
        let mut n = self.0.0.lock().unwrap();
        while *n <= 0 {
            n = self.0.1.wait(n).unwrap()
        }
        *n -= 1
    }
    pub fn release(&self) {
        *self.0.0.lock().unwrap() += 1;
        self.0.1.notify_one()
    }
}
/// A few threads that do what they are given, in order.
#[derive(Clone, Default)]
pub struct Pool(Arc<(Mutex<std::collections::VecDeque<crate::Fun<dyn Fn()>>>, Condvar)>);
static BUSY: AtomicI64 = AtomicI64::new(0);
impl Pool {
    /// Is any of them at work or about to be?
    pub fn busy() -> bool {
        BUSY.load(SeqCst) != 0
    }
    pub fn new(n: i32) -> Pool {
        let p = Pool::default();
        for i in 0..n {
            let q = p.clone();
            let t = Thread::new(
                crate::fun!(move || {
                    loop {
                        let mut l = q.0.0.lock().unwrap();
                        while l.is_empty() {
                            l = q.0.1.wait(l).unwrap()
                        }
                        let f = l.pop_front().unwrap();
                        drop(l);
                        if let Err(e) = attempt(|| f()) {
                            eprintln!("{}", e.trace())
                        }
                        drop(f);
                        crate::shared::settle();
                        BUSY.fetch_sub(1, SeqCst);
                    }
                }),
                &crate::Str::from(format!("pool-{i}")),
            );
            t.set_priority(4);
            t.start();
        }
        p
    }
    pub fn execute(&self, f: &crate::Fun<dyn Fn()>) {
        BUSY.fetch_add(1, SeqCst);
        self.0.0.lock().unwrap().push_back(f.clone());
        self.0.1.notify_one()
    }
}
/// A number that several threads count with.
pub struct Count<T>(Arc<AtomicI64>, std::marker::PhantomData<T>);
unsafe impl<T> Send for Count<T> {}
unsafe impl<T> Sync for Count<T> {}
impl<T> Clone for Count<T> {
    fn clone(&self) -> Self {
        Count(self.0.clone(), std::marker::PhantomData)
    }
}
impl<T> Default for Count<T> {
    fn default() -> Self {
        Count(Default::default(), std::marker::PhantomData)
    }
}
macro_rules! count { ($($t:ty),*) => { $(impl Count<$t> {
    pub fn new(v: $t) -> Self { Count(Arc::new(AtomicI64::new(v as i64)), std::marker::PhantomData) }
    pub fn get(&self) -> $t { self.0.load(SeqCst) as $t }
    pub fn set(&self, v: $t) { self.0.store(v as i64, SeqCst) }
    /// Adds this and gives what was there before.
    pub fn step(&self, v: $t) -> $t { self.0.fetch_add(v as i64, SeqCst) as $t }
    pub fn swap(&self, v: $t) -> $t { self.0.swap(v as i64, SeqCst) as $t }
    pub fn exchange(&self, was: $t, v: $t) -> bool { self.0.compare_exchange(was as i64, v as i64, SeqCst, SeqCst).is_ok() }
})* }; }
count!(i32, i64);
/// A value each thread has for itself.
pub struct Local<T>(Option<Arc<crate::Fun<dyn Fn() -> T>>>);
unsafe impl<T> Send for Local<T> {}
unsafe impl<T> Sync for Local<T> {}
impl<T> Clone for Local<T> {
    fn clone(&self) -> Self {
        Local(self.0.clone())
    }
}
impl<T> Default for Local<T> {
    fn default() -> Self {
        Local(None)
    }
}
thread_local!(static MINE: Var<std::collections::HashMap<usize, Box<dyn std::any::Any>>> = Var::default());
impl<T: Clone + Default + 'static> Local<T> {
    pub const NULL: Local<T> = Local(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    pub fn new() -> Self {
        Local(Some(Arc::new(crate::fun!(T::default))))
    }
    pub fn with(f: crate::Fun<dyn Fn() -> T>) -> Self {
        Local(Some(Arc::new(f)))
    }
    fn id(&self) -> usize {
        self.0.as_ref().map_or_else(|| crate::shared::null(), |a| Arc::as_ptr(a) as usize)
    }
    pub fn get(&self) -> T {
        let id = self.id();
        if let Some(v) = MINE.with(|m| m.peek().get(&id).map(|v| v.downcast_ref::<T>().unwrap().clone())) {
            return v;
        }
        let v = (self.0.as_ref().unwrap())();
        self.set(v.clone());
        v
    }
    pub fn set(&self, v: T) {
        let old = MINE.with(|m| unsafe { (*m.as_ptr()).insert(self.id(), Box::new(v)) });
        drop(old)
    }
    pub fn remove(&self) {
        let old = MINE.with(|m| unsafe { (*m.as_ptr()).remove(&self.id()) });
        drop(old)
    }
}
/// The lock of something that has none of its own, by where it lies.
pub fn lock_of(id: usize) -> &'static Monitor {
    static ALL: std::sync::LazyLock<Vec<Monitor>> = std::sync::LazyLock::new(|| (0..1024).map(|_| Monitor::default()).collect());
    &ALL[(id >> 4).wrapping_mul(0x9E3779B1) >> 7 & 1023]
}

/// How many things this computer can do at once.
pub fn cores() -> i32 {
    std::thread::available_parallelism().map_or(1, |n| n.get() as i32)
}
/// Has a thread of its own work this out.
pub fn begin<T: Clone + 'static>(t: &Task<T>) {
    let t = t.clone();
    Thread::new(crate::fun!(move || t.run()), &crate::Str::from("task")).start()
}

/// Ends the program now. Windows ends the other threads first, wherever they are, and then lets the last one clear up. When one of them had just locked
/// a shelf of the heap, the last one waited for it for ever: an invisible game that kept a whole processor core busy. So nothing is cleared up here.
/// Whatever has to be written must be written before.
pub fn quit(code: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn TerminateProcess(process: *mut std::ffi::c_void, code: u32) -> i32;
        }
        unsafe { TerminateProcess(GetCurrentProcess(), code as u32) };
    }
    std::process::exit(code)
}
