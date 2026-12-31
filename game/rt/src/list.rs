//! Lists and queues that many hold and change.
use crate::ex::{Kind, fail};
use crate::key::Key;
use crate::shared::Ref;
use crate::{Arr, Random, Var};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering::*};

#[derive(Default)]
pub struct Lock(AtomicBool);
impl Lock {
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R {
        let mut n = 0;
        while self.0.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
            n += 1;
            if n > 100 { std::thread::yield_now() } else { std::hint::spin_loop() }
        }
        struct Off<'a>(&'a AtomicBool);
        impl Drop for Off<'_> {
            fn drop(&mut self) {
                self.0.store(false, Release)
            }
        }
        let _off = Off(&self.0);
        f()
    }
}
pub struct ListIn<T> {
    lock: Lock,
    v: Var<Vec<T>>,
}
impl<T> Default for ListIn<T> {
    fn default() -> Self {
        ListIn { lock: Lock::default(), v: Var::new(Vec::new()) }
    }
}
impl<T: 'static> crate::Obj for ListIn<T> {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 2, name: "java.util.ArrayList", above: &[] };
}
pub struct List<T>(Ref<ListIn<T>>);
impl<T> Clone for List<T> {
    fn clone(&self) -> Self {
        List(self.0.clone())
    }
}
impl<T> Default for List<T> {
    fn default() -> Self {
        List(Ref::NULL)
    }
}
impl<T> PartialEq for List<T> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> List<T> {
    pub const NULL: List<T> = List(Ref::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}
impl<T: Clone + 'static> List<T> {
    pub fn new() -> Self {
        List(Ref::alloc())
    }
    pub fn from_vec(v: Vec<T>) -> Self {
        let l = Self::new();
        l.0.v.set(v);
        l
    }
    pub fn of<const N: usize>(v: [T; N]) -> Self {
        Self::from_vec(v.into())
    }
    pub fn of_arr(a: &Arr<T>) -> Self {
        Self::from_vec(a.to_vec())
    }
    pub fn copy(&self) -> Self {
        Self::from_vec(self.to_vec())
    }
    #[inline]
    fn with<R>(&self, f: impl FnOnce(&mut Vec<T>) -> R) -> R {
        let l = &*self.0;
        l.lock.with(|| f(unsafe { &mut *l.v.as_ptr() }))
    }
    fn check(i: i32, n: usize) {
        if i < 0 || i as usize >= n {
            fail(Kind::Index, &format!("Index {i} out of bounds for length {n}"))
        }
    }
    #[inline]
    pub fn size(&self) -> i32 {
        self.with(|v| v.len() as i32)
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    #[inline]
    pub fn get(&self, i: i32) -> T {
        self.with(|v| {
            Self::check(i, v.len());
            v[i as usize].clone()
        })
    }
    pub fn set(&self, i: i32, e: T) -> T {
        self.with(|v| {
            Self::check(i, v.len());
            std::mem::replace(&mut v[i as usize], e)
        })
    }
    pub fn add(&self, e: T) -> bool {
        self.with(|v| v.push(e));
        true
    }
    pub fn insert(&self, i: i32, e: T) {
        self.with(|v| {
            Self::check(i, v.len() + 1);
            v.insert(i as usize, e)
        })
    }
    pub fn add_all(&self, o: impl IntoIterator<Item = T>) -> bool {
        let l: Vec<T> = o.into_iter().collect();
        let yes = !l.is_empty();
        self.with(|v| v.extend(l));
        yes
    }
    pub fn remove_at(&self, i: i32) -> T {
        self.with(|v| {
            Self::check(i, v.len());
            v.remove(i as usize)
        })
    }
    pub fn clear(&self) {
        let old = self.with(std::mem::take);
        drop(old)
    }
    pub fn get_first(&self) -> T {
        self.get(0)
    }
    pub fn get_last(&self) -> T {
        self.get(self.size() - 1)
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.with(|v| v.clone())
    }
    pub fn to_arr(&self) -> Arr<T> {
        Arr::from_vec(self.to_vec())
    }
    /// A list of its own with these; nobody changes one through the other here.
    pub fn sub_list(&self, from: i32, to: i32) -> List<T> {
        List::from_vec(self.with(|v| v[from as usize..to as usize].to_vec()))
    }
    /// subList(from, to).clear()
    pub fn drop_range(&self, from: i32, to: i32) {
        let old: Vec<T> = self.with(|v| v.drain(from as usize..to as usize).collect());
        drop(old)
    }
    pub fn iter(&self) -> ListIter<T> {
        if self.is_null() {
            crate::shared::null()
        }
        ListIter { l: self.clone(), i: 0 }
    }
    pub fn sort(&self, f: impl Fn(&T, &T) -> i32) {
        let mut l = self.to_vec();
        l.sort_by(|a, b| f(a, b).cmp(&0));
        self.with(|v| *v = l);
    }
    pub fn remove_if(&self, f: impl Fn(&T) -> bool) -> bool {
        let l = self.to_vec();
        let n = l.len();
        let keep: Vec<T> = l.into_iter().filter(|e| !f(e)).collect();
        let yes = keep.len() != n;
        if yes {
            let old = self.with(|v| std::mem::replace(v, keep));
            drop(old);
        }
        yes
    }
    pub fn for_each(&self, f: impl Fn(&T)) {
        self.iter().for_each(|e| f(&e))
    }
    pub fn reverse(&self) {
        self.with(|v| v.reverse())
    }
    /// Collections.shuffle
    pub fn shuffle(&self, r: &Random) {
        for i in (2..=self.size()).rev() {
            let k = r.next_int_below(i);
            self.with(|v| v.swap(i as usize - 1, k as usize))
        }
    }
}
impl<T: Key + 'static> List<T> {
    pub fn index_of(&self, e: &T) -> i32 {
        self.to_vec().iter().position(|q| e.same(q)).map_or(-1, |i| i as i32)
    }
    pub fn contains(&self, e: &T) -> bool {
        self.index_of(e) >= 0
    }
    pub fn remove(&self, e: &T) -> bool {
        let i = self.index_of(e);
        if i >= 0 {
            self.remove_at(i);
        }
        i >= 0
    }
    /// In their own order.
    pub fn sorted(&self) -> List<T> {
        let l = self.copy();
        l.sort(|a, b| a.order(b));
        l
    }
    pub fn equals(&self, o: &List<T>) -> bool {
        self == o || !o.is_null() && self.size() == o.size() && self.iter().zip(o.iter()).all(|(a, b)| a.same(&b))
    }
    pub fn hash_code(&self) -> i32 {
        self.iter().fold(1i32, |h, v| crate::key::mix(h, v.hash()))
    }
}
impl<T: Key + 'static> Key for List<T> {
    fn hash(&self) -> i32 {
        self.hash_code()
    }
    fn same(&self, o: &Self) -> bool {
        self.equals(o)
    }
}
/// Goes on with the next place, also when the list changes on the way.
pub struct ListIter<T> {
    l: List<T>,
    i: i32,
}
impl<T: Clone + 'static> Iterator for ListIter<T> {
    type Item = T;
    #[inline]
    fn next(&mut self) -> Option<T> {
        let i = self.i as usize;
        self.i += 1;
        self.l.with(|v| v.get(i).cloned())
    }
}
/// An iterator that can take out what it has just given: java.util.Iterator.
pub struct Walk<T> {
    l: List<T>,
    i: Var<i32>,
}
impl<T: Clone + 'static> Walk<T> {
    pub fn new(l: &List<T>) -> Walk<T> {
        Walk { l: l.clone(), i: Var::new(0) }
    }
    pub fn has_next(&self) -> bool {
        self.i.get() < self.l.size()
    }
    pub fn next(&self) -> T {
        self.l.get(self.i.inc())
    }
    pub fn remove(&self) {
        self.l.remove_at(self.i.get() - 1);
        self.i.sub(1);
    }
}
impl<T: Clone + 'static> IntoIterator for &List<T> {
    type Item = T;
    type IntoIter = ListIter<T>;
    fn into_iter(self) -> ListIter<T> {
        self.iter()
    }
}

/// A queue with two ends.
pub struct DequeIn<T> {
    lock: Lock,
    v: Var<VecDeque<T>>,
}
impl<T> Default for DequeIn<T> {
    fn default() -> Self {
        DequeIn { lock: Lock::default(), v: Var::new(VecDeque::new()) }
    }
}
impl<T: 'static> crate::Obj for DequeIn<T> {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 3, name: "java.util.ArrayDeque", above: &[] };
}
pub struct Deque<T>(Ref<DequeIn<T>>);
impl<T> Clone for Deque<T> {
    fn clone(&self) -> Self {
        Deque(self.0.clone())
    }
}
impl<T> Default for Deque<T> {
    fn default() -> Self {
        Deque(Ref::NULL)
    }
}
impl<T> PartialEq for Deque<T> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
/// What `poll` gives when there is nothing: null for objects.
pub trait Null {
    type Or;
    fn some(self) -> Self::Or;
    fn none() -> Self::Or;
}
macro_rules! boxed { ($($t:ty),*) => { $(impl Null for $t { type Or = Option<$t>; fn some(self) -> Option<$t> { Some(self) } fn none() -> Option<$t> { None } })* }; }
boxed!(i8, i16, u16, i32, i64, f32, f64, bool);
macro_rules! nullable { ($([$($g:tt)*] $t:ty),* $(,)?) => { $(impl<$($g)*> Null for $t { type Or = $t; fn some(self) -> $t { self } fn none() -> $t { Default::default() } })* }; }
nullable!([] crate::Str, [T] Ref<T>, [T] Arr<T>, [T] List<T>, [T] Deque<T>, [T: ?Sized] crate::Fun<T>, [K, V] crate::Map<K, V>, [T] crate::Set<T>, [] crate::Path, [] crate::Ex, [] Random);

impl<T> Deque<T> {
    pub const NULL: Deque<T> = Deque(Ref::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}
impl<T: Clone + 'static> Deque<T> {
    pub fn new() -> Self {
        Deque(Ref::alloc())
    }
    pub fn of(l: impl IntoIterator<Item = T>) -> Self {
        let d = Self::new();
        d.add_all(l);
        d
    }
    fn with<R>(&self, f: impl FnOnce(&mut VecDeque<T>) -> R) -> R {
        let l = &*self.0;
        l.lock.with(|| f(unsafe { &mut *l.v.as_ptr() }))
    }
    pub fn size(&self) -> i32 {
        self.with(|v| v.len() as i32)
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    pub fn add(&self, e: T) -> bool {
        self.with(|v| v.push_back(e));
        true
    }
    pub fn add_last(&self, e: T) {
        self.add(e);
    }
    pub fn add_first(&self, e: T) {
        self.with(|v| v.push_front(e))
    }
    pub fn push(&self, e: T) {
        self.add_first(e)
    }
    pub fn add_all(&self, l: impl IntoIterator<Item = T>) -> bool {
        let l: Vec<T> = l.into_iter().collect();
        self.with(|v| v.extend(l));
        true
    }
    pub fn clear(&self) {
        let old = self.with(std::mem::take);
        drop(old)
    }
    fn want(v: Option<T>) -> T {
        v.unwrap_or_else(|| fail(Kind::Runtime, "nothing left in the queue"))
    }
    pub fn pop(&self) -> T {
        Self::want(self.with(|v| v.pop_front()))
    }
    pub fn remove_first(&self) -> T {
        self.pop()
    }
    pub fn remove_last(&self) -> T {
        Self::want(self.with(|v| v.pop_back()))
    }
    pub fn iter(&self) -> std::vec::IntoIter<T> {
        self.to_vec().into_iter()
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.with(|v| v.iter().cloned().collect())
    }
    pub fn remove_if(&self, f: impl Fn(&T) -> bool) -> bool {
        let n = self.size();
        let keep: VecDeque<T> = self.to_vec().into_iter().filter(|e| !f(e)).collect();
        let yes = keep.len() as i32 != n;
        let old = self.with(|v| std::mem::replace(v, keep));
        drop(old);
        yes
    }
}
impl<T: Clone + Null + 'static> Deque<T> {
    fn or(v: Option<T>) -> T::Or {
        v.map_or_else(T::none, T::some)
    }
    pub fn poll(&self) -> T::Or {
        Self::or(self.with(|v| v.pop_front()))
    }
    pub fn poll_first(&self) -> T::Or {
        self.poll()
    }
    pub fn poll_last(&self) -> T::Or {
        Self::or(self.with(|v| v.pop_back()))
    }
    pub fn peek(&self) -> T::Or {
        Self::or(self.with(|v| v.front().cloned()))
    }
    pub fn peek_last(&self) -> T::Or {
        Self::or(self.with(|v| v.back().cloned()))
    }
}
impl<T: Key + 'static> Deque<T> {
    pub fn contains(&self, e: &T) -> bool {
        self.to_vec().iter().any(|q| e.same(q))
    }
    pub fn remove(&self, e: &T) -> bool {
        let at = self.to_vec().iter().position(|q| e.same(q));
        if let Some(i) = at {
            let old = self.with(|v| v.remove(i));
            drop(old)
        }
        at.is_some()
    }
}
impl<T: Clone + 'static> IntoIterator for &Deque<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The smallest first: java.util.PriorityQueue with its heap, so that equal ones come out in the same order as ever.
pub struct Heap<T> {
    v: Var<Vec<T>>,
    f: crate::Fun<dyn Fn(&T, &T) -> i32>,
}
impl<T> Default for Heap<T> {
    fn default() -> Self {
        Heap { v: Var::new(Vec::new()), f: crate::Fun::NULL }
    }
}
impl<T: 'static> crate::Obj for Heap<T> {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 4, name: "java.util.PriorityQueue", above: &[] };
}
impl<T: Clone + Null + 'static> Heap<T> {
    pub fn by(f: impl Fn(&T, &T) -> i32 + 'static) -> Heap<T> {
        Heap { v: Var::new(Vec::new()), f: crate::fun!(f) }
    }
    #[allow(clippy::mut_from_ref)]
    fn all(&self) -> &mut Vec<T> {
        unsafe { &mut *self.v.as_ptr() }
    }
    pub fn size(&self) -> i32 {
        self.all().len() as i32
    }
    pub fn is_empty(&self) -> bool {
        self.all().is_empty()
    }
    pub fn clear(&self) {
        self.all().clear()
    }
    pub fn add(&self, e: T) -> bool {
        let q = self.all();
        q.push(e.clone());
        let mut k = q.len() - 1;
        while k > 0 {
            let p = (k - 1) >> 1;
            if (self.f)(&e, &q[p]) >= 0 {
                break;
            }
            q.swap(k, p);
            k = p;
        }
        true
    }
    pub fn poll(&self) -> T::Or {
        let q = self.all();
        if q.is_empty() {
            return T::none();
        }
        let first = q[0].clone();
        let x = q.pop().unwrap();
        let n = q.len();
        if n > 0 {
            let mut k = 0;
            while k < n >> 1 {
                let mut c = 2 * k + 1;
                if c + 1 < n && (self.f)(&q[c], &q[c + 1]) > 0 {
                    c += 1;
                }
                if (self.f)(&x, &q[c]) <= 0 {
                    break;
                }
                q[k] = q[c].clone();
                k = c;
            }
            q[k] = x;
        }
        first.some()
    }
}
