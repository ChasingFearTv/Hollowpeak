#[allow(unused_imports)]
use crate::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};

struct Waiting {
    r: Fun<dyn Fn()>,
    owner: Any,
}
#[derive(Default)]
struct Line {
    /// By priority, then in the order they came.
    all: BTreeMap<(i32, i64), Waiting>,
    /// 0: all work, 1: nobody begins anything, 2: everybody lets go of what was overwritten, 3: all rest.
    rest: u8,
    /// So many have done what `rest` asks for.
    here: i32,
    idle: i32,
}
#[derive(Default)]
struct Queue {
    line: Mutex<Line>,
    more: Condvar,
    /// Somebody has done what `rest` asks for.
    done: Condvar,
}
static ALL: Mutex<Vec<Ref<Jobs>>> = Mutex::new(Vec::new());
/// Something that owned work was closed: what hung on it can go.
static CLOSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Worker pool with priorities (lower runs first). Uses most cores but leaves room for the main thread, driver and audio.
#[derive(Default)]
pub struct Jobs {
    q: Queue,
    seq: Fin<Count<i64>>,
    th: Fin<Arr<Thread>>,
    stop: Vol<bool>,
    pub threads: Fin<i32>,
}
impl rt::Obj for Jobs {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 60002, name: "engine.core.Jobs", above: &[] };
}
impl Jobs {
    pub fn new() -> Ref<Jobs> { Jobs::new_1(rt::text::setting_int(&s!("hp.threads"), max(2, min(28, rt::threads::cores() - 4)))) }
    pub fn new_1(n: i32) -> Ref<Jobs> {
        let it = Ref::<Jobs>::alloc();
        Fin::init(&it.seq, Count::<i64>::new(0));
        Fin::init(&it.threads, n);
        Fin::init(&it.th, Arr::<Thread>::new(n));
        for i in 0..n {
            let this = it.clone();
            let t = Thread::new(fun!(move || this.run()), &cat!("worker-", i));
            t.set_priority(3);
            it.th.set(i, t.clone());
            t.start();
        }
        ALL.lock().unwrap().push(it.clone());
        it
    }
    fn run(&self) {
        loop {
            let next = {
                let mut q = self.q.line.lock().unwrap();
                q.idle += 1;
                loop {
                    if self.stop.get() { return; }
                    if q.rest != 0 {
                        q = self.pause(q);
                        continue;
                    }
                    if let Some((_, w)) = q.all.pop_first() {
                        q.idle -= 1;
                        break w.r;
                    }
                    q = self.q.more.wait(q).unwrap();
                }
            };
            if let Err(e) = attempt(|| next()) {
                if self.stop.get() { return; } // interrupted because the game closes
                Log::error(&s!("worker task failed"), &e);
            }
        }
    }
    /// A worker rests until it may go on.
    fn pause<'a>(&'a self, mut q: std::sync::MutexGuard<'a, Line>) -> std::sync::MutexGuard<'a, Line> {
        q.here += 1;
        self.q.done.notify_all();
        while q.rest == 1 { q = self.q.more.wait(q).unwrap(); }
        if q.rest != 2 { return q; }
        drop(q);
        rt::shared::settle();
        q = self.q.line.lock().unwrap();
        q.here += 1;
        self.q.done.notify_all();
        while q.rest >= 2 { q = self.q.more.wait(q).unwrap(); }
        q
    }
    /// Does this while no worker does anything, if they all come to rest within so many ms.
    fn resting(&self, ms: u64, f: &mut dyn FnMut()) -> bool {
        let n = self.threads.get();
        let ask = |rest: u8, ms: u64| {
            let mut q = self.q.line.lock().unwrap();
            q.rest = rest;
            q.here = 0;
            self.q.more.notify_all();
            self.q.done.wait_timeout_while(q, std::time::Duration::from_millis(ms), |q| q.here < n).unwrap().0.here >= n
        };
        let yes = ask(1, ms) && ask(2, 1000);
        if yes {
            self.q.line.lock().unwrap().rest = 3;
            f();
        }
        self.q.line.lock().unwrap().rest = 0;
        self.q.more.notify_all();
        yes
    }
    /// Once a frame: frees what only holds itself (see rt::cycles), after a world was closed and, when nobody works anyway, after enough new land.
    pub fn tidy() {
        use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
        static FRAME: AtomicI32 = AtomicI32::new(0);
        /// Frames after a world was closed: some of it is held until the next one is open, however long that takes.
        const WHEN: [i32; 8] = [2, 60, 120, 300, 600, 1200, 2400, i32::MAX];
        static STEP: AtomicI32 = AtomicI32::new(WHEN.len() as i32 - 1);
        if CLOSED.swap(false, Relaxed) {
            STEP.store(0, Relaxed);
            FRAME.store(0, Relaxed);
        }
        let (frame, step) = (FRAME.fetch_add(1, Relaxed), STEP.load(Relaxed));
        let whole = frame >= WHEN[step as usize] && (step == 0 || frame % 20 == 0);
        let new = rt::cycles::fresh();
        if !whole && (new < 64 || frame % 30 != 0) || rt::threads::Pool::busy() { return; }
        let all = ALL.lock().unwrap().clone();
        let [j] = &all[..] else { return };
        if !whole && new < 1024 {
            let q = j.q.line.lock().unwrap();
            if !q.all.is_empty() || q.idle < j.threads.get() { return; }
        }
        let t = std::time::Instant::now();
        let mut found = rt::cycles::Found::default();
        let mut wait = 0.;
        let yes = j.resting(if whole { 400 } else { 40 }, &mut || {
            wait = t.elapsed().as_secs_f64() * 1000.;
            found = rt::cycles::collect(if whole { 2 } else { 1 });
        });
        if whole && (yes || step == 0) { STEP.store(step + 1, Relaxed); }
        if std::env::var_os("HP_TRACE").is_some() {
            println!("tidy: {} {:?}, waited {wait:.1} ms, all {:.1} ms", if yes { if whole { "whole" } else { "land" } } else { "nobody came to rest" }, found, t.elapsed().as_secs_f64() * 1000.);
        }
    }
    pub fn submit(&self, prio: i32, r: &Fun<dyn Fn()>) { self.submit_3(prio, r, &Any::NULL); }
    /// Work that belongs to something which may be closed before it is done, see drop.
    pub fn submit_3(&self, prio: i32, r: &Fun<dyn Fn()>, owner: &Any) {
        self.q.line.lock().unwrap().all.insert((prio, self.seq.step(1)), Waiting { r: r.clone(), owner: owner.clone() });
        self.q.more.notify_one();
    }
    /// Forgets all waiting work of an owner. What is running already finishes.
    pub fn drop_(&self, owner: &Any) {
        // what is forgotten may hold the last hands on something, which then wants this queue itself
        let gone: Vec<Waiting> = self.q.line.lock().unwrap().all.extract_if(.., |_, w| w.owner == *owner).map(|x| x.1).collect();
        drop(gone);
        CLOSED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    /// Has every worker run something once, before anything else, for example to drop what it keeps for itself. Does not wait.
    pub fn each(&self, r: &Fun<dyn Fn()>) {
        let all = Arc::new((Mutex::new(0), Condvar::new()));
        let n = self.threads.get();
        for _ in 0..n {
            let (r, all) = (r.clone(), all.clone());
            self.submit(i32::MIN, &fun!(move || {
                r();
                // nobody takes a second one before all have had theirs; a busy worker comes later
                let mut here = all.0.lock().unwrap();
                *here += 1;
                all.1.notify_all();
                let _ = all.1.wait_timeout_while(here, std::time::Duration::from_secs(3), |h| *h < n).unwrap();
            }));
        }
    }
    pub fn pending(&self) -> i32 { self.q.line.lock().unwrap().all.len() as i32 }
    pub fn close(&self) {
        self.stop.set(true);
        let gone = std::mem::take(&mut self.q.line.lock().unwrap().all);
        self.q.more.notify_all();
        for t in self.th.iter() { t.interrupt(); }
        for t in self.th.iter() { t.join(500); }
        drop(gone);
    }
}
