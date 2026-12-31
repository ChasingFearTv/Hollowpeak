#[allow(unused_imports)]
use crate::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};

struct Waiting {
    r: Fun<dyn Fn()>,
    owner: Any,
}
#[derive(Default)]
struct Queue {
    /// By priority, then in the order they came.
    all: Mutex<BTreeMap<(i32, i64), Waiting>>,
    more: Condvar,
}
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
        it
    }
    fn run(&self) {
        loop {
            let next = {
                let mut q = self.q.all.lock().unwrap();
                loop {
                    if self.stop.get() { return; }
                    if let Some((_, w)) = q.pop_first() { break w.r; }
                    q = self.q.more.wait(q).unwrap();
                }
            };
            if let Err(e) = attempt(|| next()) {
                if self.stop.get() { return; } // interrupted because the game closes
                Log::error(&s!("worker task failed"), &e);
            }
        }
    }
    pub fn submit(&self, prio: i32, r: &Fun<dyn Fn()>) { self.submit_3(prio, r, &Any::NULL); }
    /// Work that belongs to something which may be closed before it is done, see drop.
    pub fn submit_3(&self, prio: i32, r: &Fun<dyn Fn()>, owner: &Any) {
        self.q.all.lock().unwrap().insert((prio, self.seq.step(1)), Waiting { r: r.clone(), owner: owner.clone() });
        self.q.more.notify_one();
    }
    /// Forgets all waiting work of an owner. What is running already finishes.
    pub fn drop_(&self, owner: &Any) {
        // what is forgotten may hold the last hands on something, which then wants this queue itself
        let gone: Vec<Waiting> = self.q.all.lock().unwrap().extract_if(.., |_, w| w.owner == *owner).map(|x| x.1).collect();
        drop(gone);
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
    pub fn pending(&self) -> i32 { self.q.all.lock().unwrap().len() as i32 }
    pub fn close(&self) {
        self.stop.set(true);
        let gone = std::mem::take(&mut *self.q.all.lock().unwrap());
        self.q.more.notify_all();
        for t in self.th.iter() { t.interrupt(); }
        for t in self.th.iter() { t.join(500); }
        drop(gone);
    }
}
