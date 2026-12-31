//! Objects that hold each other and that nobody else holds. Counted pointers alone never free those, Java's memory did. Now and then, while the workers rest,
//! this follows the pointers from the classes that are known to end up in such rings and compares how often each object is held with how many of the pointers
//! were found. Whatever is held more often than that is in use, with all it leads to; the rest can go. What cannot be looked into, like functions and tasks,
//! counts as somebody who still holds it: in doubt an object stays.
use crate::Any;
use crate::shared::Obj;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering::*};

/// What a place in memory holds, as far as pointers go.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum What {
    Nothing,
    Object,
    Array,
    Any,
}
/// Everything that is one pointer to an object looks the same, whatever it points to, and so do arrays: the name of the type tells.
pub(crate) fn what<T>() -> What {
    if !std::mem::needs_drop::<T>() {
        return What::Nothing;
    }
    let mut n = std::any::type_name::<T>();
    while let Some(q) = n.strip_prefix("rt::shared::Var<").or_else(|| n.strip_prefix("rt::shared::Fin<")) {
        n = q
    }
    let one = size_of::<T>() == size_of::<usize>();
    match n.split('<').next().unwrap() {
        "rt::shared::Ref" | "rt::list::List" | "rt::list::Deque" | "rt::map::Map" | "rt::map::Set" if one => What::Object,
        "rt::arr::Arr" if one => What::Array,
        n if n.trim_end_matches('>') == "rt::any::Any" => What::Any,
        _ => What::Nothing,
    }
}
/// What is known about arrays of a type.
pub(crate) struct Kind {
    pub look: unsafe fn(*const u8, i32, &mut Trace),
    pub plain: bool,
}
pub(crate) unsafe fn look_all<T>(p: *const u8, n: i32, to: &mut Trace) {
    let w = what::<T>();
    if w != What::Nothing {
        for i in 0..n as usize {
            unsafe { to.look(w, (p as *const T).add(i) as *const u8) }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Is {
    Object,
    Array,
    /// Something known by what it answers to: a counted one of Rust, looked into right away.
    Face,
}
struct Node {
    at: usize,
    is: Is,
    held: u32,
    found: u32,
    /// Where it leads to, in `ways`.
    from: u32,
    to: u32,
    used: bool,
    /// For faces: both halves of the pointer and what looks into it.
    face: Option<([usize; 2], unsafe fn([usize; 2], usize, &mut Trace), usize)>,
}
pub struct Trace {
    nodes: Vec<Node>,
    by: HashMap<usize, u32, Quick>,
    ways: Vec<u32>,
    /// Objects of this height and above are not looked into.
    wall: u8,
}
#[derive(Clone, Copy, Default)]
struct Quick;
struct QuickNow(u64);
impl std::hash::BuildHasher for Quick {
    type Hasher = QuickNow;
    fn build_hasher(&self) -> QuickNow {
        QuickNow(0)
    }
}
impl std::hash::Hasher for QuickNow {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {}
    fn write_usize(&mut self, v: usize) {
        self.0 = (v as u64 >> 4).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(26)
    }
}
impl Trace {
    unsafe fn look(&mut self, w: What, p: *const u8) {
        unsafe {
            match w {
                What::Nothing => {}
                What::Any => {
                    if let Some(o) = (*(p as *const Any)).held() {
                        self.way(o, Is::Object)
                    }
                }
                What::Object => self.way(*(p as *const usize), Is::Object),
                What::Array => self.way(*(p as *const usize), Is::Array),
            }
        }
    }
    unsafe fn way(&mut self, at: usize, is: Is) {
        if at == 0 {
            return;
        }
        unsafe {
            if is == Is::Object && crate::shared::info(at).wall >= self.wall || is == Is::Array && crate::arr::kind(at).plain {
                return;
            }
            let n = self.node(at, is);
            self.nodes[n as usize].found += 1;
            self.ways.push(n)
        }
    }
    unsafe fn node(&mut self, at: usize, is: Is) -> u32 {
        let next = self.nodes.len() as u32;
        *self.by.entry(at).or_insert_with(|| {
            let held = unsafe {
                match is {
                    Is::Object => crate::shared::held(at),
                    Is::Array => crate::arr::held(at),
                    Is::Face => 0,
                }
            };
            self.nodes.push(Node { at, is, held, found: 0, from: 0, to: 0, used: false, face: None });
            next
        })
    }
}
/// Looks at a field, or at anything that holds pointers.
#[inline]
pub fn see<T>(v: &T, to: &mut Trace) {
    unsafe { to.look(what::<T>(), v as *const T as *const u8) }
}
/// Looks at something that is known by what it answers to only: `f` shows what it holds.
pub fn see_face<T: ?Sized>(v: &crate::Fun<T>, to: &mut Trace, f: fn(&T, &mut Trace)) {
    let Some(a) = v.counted() else { return };
    let p = std::sync::Arc::as_ptr(a);
    if size_of::<*const T>() != 16 {
        return;
    }
    unsafe fn call<T: ?Sized>(v: [usize; 2], f: usize, to: &mut Trace) {
        unsafe {
            let f: fn(&T, &mut Trace) = std::mem::transmute(f);
            f(&*std::mem::transmute_copy::<[usize; 2], *const T>(&v), to)
        }
    }
    unsafe {
        let n = to.node(p as *const u8 as usize, Is::Face);
        let q = &mut to.nodes[n as usize];
        q.held = std::sync::Arc::strong_count(a) as u32;
        q.found += 1;
        q.face = Some((std::mem::transmute_copy(&p), call::<T>, f as usize));
        to.ways.push(n)
    }
}
/// Looks at many of a type.
pub fn see_all<'a, T: 'a>(all: impl Iterator<Item = &'a T>, to: &mut Trace) {
    let w = what::<T>();
    if w != What::Nothing {
        for v in all {
            unsafe { to.look(w, v as *const T as *const u8) }
        }
    }
}

static WATCHED: Mutex<Option<HashSet<usize>>> = Mutex::new(None);
/// How many were made since they were last looked through.
static NEW: AtomicI32 = AtomicI32::new(0);
/// One of a class that ends up in rings has been made.
pub(crate) fn watch(at: usize) {
    WATCHED.lock().unwrap().get_or_insert_default().insert(at);
    NEW.fetch_add(1, Relaxed);
}
pub(crate) fn unwatch(at: usize) {
    if let Some(w) = WATCHED.lock().unwrap().as_mut() {
        w.remove(&at);
    }
}
pub fn fresh() -> i32 {
    NEW.load(Relaxed)
}
/// What came of it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Found {
    pub seen: usize,
    pub freed: usize,
}
/// Frees all rings that lead through what is watched. Nobody else may be working with any of it meanwhile. `wall`: objects at least this high are left out,
/// 2 looks through a whole world, 1 only through what lies in it.
pub fn collect(wall: u8) -> Found {
    crate::shared::settle();
    NEW.store(0, Relaxed);
    let from: Vec<usize> = WATCHED.lock().unwrap().iter().flatten().copied().collect();
    let mut t = Trace { nodes: vec![], by: HashMap::default(), ways: vec![], wall };
    unsafe {
        for at in from {
            if crate::shared::info(at).wall < wall {
                t.node(at, Is::Object);
            }
        }
        let mut i = 0;
        while i < t.nodes.len() {
            let (at, is, first) = (t.nodes[i].at, t.nodes[i].is, t.ways.len() as u32);
            match is {
                Is::Object => (crate::shared::info(at).trace)(at as *const u8, &mut t),
                Is::Array => (crate::arr::kind(at).look)(at as *const u8, crate::arr::length(at), &mut t),
                Is::Face => {
                    let (v, f, g) = t.nodes[i].face.unwrap();
                    f(v, g, &mut t)
                }
            }
            (t.nodes[i].from, t.nodes[i].to) = (first, t.ways.len() as u32);
            i += 1;
        }
        // held by somebody else: used, and so is all it leads to
        let mut open: Vec<u32> = (0..t.nodes.len() as u32).filter(|&i| t.nodes[i as usize].held > t.nodes[i as usize].found).collect();
        for &i in &open {
            t.nodes[i as usize].used = true
        }
        while let Some(i) = open.pop() {
            for w in t.nodes[i as usize].from..t.nodes[i as usize].to {
                let q = t.ways[w as usize];
                if !std::mem::replace(&mut t.nodes[q as usize].used, true) {
                    open.push(q)
                }
            }
        }
        #[cfg(feature = "census")]
        if wall > 1 {
            // who holds the large ones: classes that were found, and how many hands remain unknown
            for (i, n) in t.nodes.iter().enumerate().filter(|(_, n)| n.is == Is::Object && crate::shared::info(n.at).wall == 1) {
                let by: Vec<_> = t.nodes.iter().filter(|q| t.ways[q.from as usize..q.to as usize].contains(&(i as u32))).map(|q| format!("{}{}", match q.is { Is::Object => crate::shared::info(q.at).class.name, Is::Array => "array", Is::Face => "face" }, if q.held > q.found { "!" } else { "" })).collect();
                println!("cycles: {} held {} found {} by {by:?}", crate::shared::info(n.at).class.name, n.held, n.found);
                // the shortest ways from somebody unknown to it
                let name = |i: usize| match t.nodes[i].is {
                    Is::Object => crate::shared::info(t.nodes[i].at).class.name,
                    Is::Array => "array",
                    Is::Face => "face",
                };
                let mut to = vec![usize::MAX; t.nodes.len()];
                to[i] = i;
                let (mut line, mut at, mut told) = (vec![i], 0, 0);
                while at < line.len() && told < 4 {
                    let q = line[at];
                    at += 1;
                    if t.nodes[q].held > t.nodes[q].found {
                        told += 1;
                        let (mut way, mut j) = (vec![format!("{} ({} of {} found)", name(q), t.nodes[q].found, t.nodes[q].held)], q);
                        while j != i {
                            j = to[j];
                            way.push(name(j).to_string())
                        }
                        println!("cycles:   {}", way.join(" > "));
                        continue;
                    }
                    for (k, m) in t.nodes.iter().enumerate() {
                        if to[k] == usize::MAX && t.ways[m.from as usize..m.to as usize].contains(&(q as u32)) {
                            to[k] = q;
                            line.push(k)
                        }
                    }
                }
                if n.held > n.found {
                    crate::census::hands::report(8)
                }
            }
        }
        // each is kept until all have let go of each other
        let gone: Vec<usize> = t.nodes.iter().filter(|n| !n.used && n.is == Is::Object).map(|n| n.at).collect();
        for &at in &gone {
            crate::shared::keep(at)
        }
        for &at in &gone {
            (crate::shared::info(at).clear)(at as *mut u8)
        }
        for &at in &gone {
            crate::shared::let_go(at)
        }
        Found { seen: t.nodes.len(), freed: gone.len() }
    }
}
/// Can objects of this type be looked at from here on?
pub(crate) const fn high<T: Obj>() -> u8 {
    T::WALL
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::{Class, Fin, Ref, Var, Weak};
    use crate::{Arr, Deque, Fun, List, Map, Set};
    use std::sync::atomic::AtomicI32;
    static ALIVE: AtomicI32 = AtomicI32::new(0);
    struct Life;
    impl Default for Life {
        fn default() -> Self {
            ALIVE.fetch_add(1, Relaxed);
            Life
        }
    }
    impl Drop for Life {
        fn drop(&mut self) {
            ALIVE.fetch_sub(1, Relaxed);
        }
    }
    trait Face {
        fn seen_(&self, to: &mut Trace);
    }
    impl Face for Ref<Knot> {
        fn seen_(&self, to: &mut Trace) {
            see(self, to)
        }
    }
    #[derive(Default)]
    struct Knot {
        a: Var<Ref<Knot>>,
        arr: Fin<Arr<Ref<Knot>>>,
        list: Var<List<Ref<Knot>>>,
        map: Var<Map<i64, Ref<Knot>>>,
        any: Var<Any>,
        q: Var<Deque<Arr<Ref<Knot>>>>,
        f: Var<Fun<dyn Fn()>>,
        face: Var<Fun<dyn Face>>,
        _life: Life,
    }
    impl Obj for Knot {
        const CLASS: Class = Class { id: 1, name: "Knot", above: &[] };
        const WATCHED: bool = true;
        fn trace_(&self, to: &mut Trace) {
            see(&self.a, to);
            see(&self.arr, to);
            see(&self.list, to);
            see(&self.map, to);
            see(&self.any, to);
            see(&self.q, to);
            see(&self.f, to);
            see_face(self.face.peek(), to, |f, to| f.seen_(to));
        }
    }
    fn knot() -> Ref<Knot> {
        let k = Ref::<Knot>::alloc();
        Fin::init(&k.arr, Arr::new(2));
        k.list.set(List::new());
        k.map.set(Map::new());
        k.q.set(Deque::new());
        k
    }
    #[test]
    fn names() {
        assert_eq!(what::<Var<Ref<Knot>>>(), What::Object);
        assert_eq!(what::<Fin<Map<i64, Arr<i32>>>>(), What::Object);
        assert_eq!(what::<Set<i64>>(), What::Object);
        assert_eq!(what::<Fin<List<i32>>>(), What::Object);
        assert_eq!(what::<Deque<i32>>(), What::Object);
        assert_eq!(what::<Var<Arr<Arr<f32>>>>(), What::Array);
        assert_eq!(what::<Any>(), What::Any);
        assert_eq!(what::<Var<Any>>(), What::Any);
        assert_eq!(what::<Fun<dyn Fn()>>(), What::Nothing);
        assert_eq!(what::<Var<i32>>(), What::Nothing);
        assert_eq!(what::<crate::Str>(), What::Nothing);
    }
    #[test]
    fn rings() {
        let n = || {
            crate::shared::settle();
            ALIVE.load(Relaxed)
        };
        // a ring through every kind of holder
        let (a, b, c, d, e) = (knot(), knot(), knot(), knot(), knot());
        a.a.set(b.clone());
        b.arr.set(1, c.clone());
        c.list.get().add(d.clone());
        d.map.get().put(7, e.clone());
        e.any.set(Any::of(a.clone()));
        e.q.get().add(Arr::of([a.clone(), b.clone()]));
        let w = Weak::of(&c);
        drop((b, c, d, e));
        assert_eq!((collect(1).freed, n()), (0, 5)); // `a` is still in hand
        assert!(!w.get().is_null());
        drop(a);
        assert_eq!(n(), 5);
        assert!(collect(1).freed >= 5);
        assert_eq!(n(), 0);
        assert!(w.get().is_null());
        // one used from outside keeps what it leads to, not what leads to it
        let (a, b, c) = (knot(), knot(), knot());
        a.a.set(a.clone());
        a.arr.set(0, b.clone());
        b.a.set(c.clone());
        c.a.set(b.clone());
        drop((a, c));
        collect(1);
        assert_eq!((n(), b.a.get().a.get() == b), (2, true));
        // through a face, held twice, then also from outside
        let (p, q) = (knot(), knot());
        let f: Fun<dyn Face> = Fun::of(std::sync::Arc::new(q.clone()));
        p.face.set(f.clone());
        q.face.set(f.clone());
        q.a.set(p.clone());
        drop((p, q));
        collect(1);
        assert_eq!(n(), 4);
        drop(f);
        collect(1);
        assert_eq!(n(), 2);
        // a function that holds one cannot be looked into: all stays until it goes
        let k = b.clone();
        b.a.get().f.set(crate::fun!(move || drop(k.clone())));
        drop(b);
        collect(1);
        assert_eq!(n(), 2);
        let all: Vec<usize> = WATCHED.lock().unwrap().iter().flatten().copied().collect();
        for at in all {
            unsafe { (*(at as *const Knot)).f.set(Fun::NULL) }
        }
        collect(1);
        assert_eq!(n(), 0);
        assert!(WATCHED.lock().unwrap().iter().flatten().next().is_none());
    }
}
