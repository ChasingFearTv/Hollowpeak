//! Arrays: a fixed number of values that everybody who holds the array sees and changes.
use crate::cycles::{Kind, look_all};
use crate::ex::fail;
use crate::key::Key;
use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::ops::Index;
use std::sync::atomic::{AtomicU32, Ordering::*, fence};

#[repr(C)]
struct Head {
    count: AtomicU32,
    len: i32,
    kind: &'static Kind,
}
pub(crate) unsafe fn kind(at: usize) -> &'static Kind {
    unsafe { (*((at - 16) as *const Head)).kind }
}
pub(crate) unsafe fn length(at: usize) -> i32 {
    unsafe { (*((at - 16) as *const Head)).len }
}
pub(crate) unsafe fn held(at: usize) -> u32 {
    unsafe { (*((at - 16) as *const Head)).count.load(Relaxed) }
}
/// The head and then the values, or null.
#[repr(transparent)]
pub struct Arr<T>(*mut T);
unsafe impl<T> Send for Arr<T> {}
unsafe impl<T> Sync for Arr<T> {}

#[cold]
#[inline(never)]
pub(crate) fn outside(i: i32, n: i32) -> ! {
    fail(crate::ex::Kind::Index, &format!("Index {i} out of bounds for length {n}"))
}
fn layout<T>(n: usize) -> Layout {
    Layout::from_size_align(16 + n * size_of::<T>(), 16).expect("array too large")
}

impl<T> Arr<T> {
    pub const NULL: Arr<T> = Arr(std::ptr::null_mut());
    #[inline]
    fn head(&self) -> &Head {
        if self.0.is_null() {
            crate::shared::null()
        }
        unsafe { &*((self.0 as *const u8).sub(16) as *const Head) }
    }
    fn room(n: usize) -> *mut T {
        unsafe {
            let l = layout::<T>(n);
            let p = alloc(l);
            if p.is_null() {
                handle_alloc_error(l)
            }
            (p as *mut Head).write(Head { count: AtomicU32::new(1), len: n as i32, kind: const { &Kind { look: look_all::<T>, plain: !std::mem::needs_drop::<T>() } } });
            crate::census::count(std::any::type_name::<Arr<T>>(), 1, l.size());
            crate::heap::array(l.size(), true);
            p.add(16) as *mut T
        }
    }
    pub fn from_vec(mut v: Vec<T>) -> Arr<T> {
        unsafe {
            let p = Self::room(v.len());
            std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
            v.set_len(0);
            Arr(p)
        }
    }
    pub fn of<const N: usize>(v: [T; N]) -> Arr<T> {
        unsafe {
            let p = Self::room(N);
            (p as *mut [T; N]).write(v);
            Arr(p)
        }
    }
    pub fn new(n: i32) -> Arr<T>
    where
        T: Default,
    {
        Self::make(n, |_| T::default())
    }
    pub fn make(n: i32, mut f: impl FnMut(i32) -> T) -> Arr<T> {
        if n < 0 {
            fail(crate::ex::Kind::Index, &format!("array of {n}"))
        }
        let p = Self::room(n as usize);
        for i in 0..n {
            unsafe { p.add(i as usize).write(f(i)) }
        }
        Arr(p)
    }
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    #[inline]
    pub fn len(&self) -> i32 {
        self.head().len
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[inline]
    fn at(&self, i: i32) -> *mut T {
        let n = self.head().len;
        if i as u32 >= n as u32 {
            outside(i, n)
        }
        unsafe { self.0.add(i as usize) }
    }
    #[inline]
    pub fn set(&self, i: i32, v: T) {
        crate::shared::late(unsafe { std::ptr::replace(self.at(i), v) })
    }
    /// Sets it and gives the new value.
    #[inline]
    pub fn put(&self, i: i32, v: T) -> T
    where
        T: Clone,
    {
        self.set(i, v.clone());
        v
    }
    #[inline]
    pub fn as_ptr(&self) -> *mut T {
        self.0
    }
    /// All values, to be looked at while nobody changes them.
    #[inline]
    pub fn slice(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.0, self.len() as usize) }
    }
    #[allow(clippy::mut_from_ref)]
    #[inline]
    pub unsafe fn slice_mut(&self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.0, self.len() as usize) }
    }
    pub fn iter(&self) -> ArrIter<T> {
        self.head();
        ArrIter { a: self.clone(), i: 0 }
    }
    pub fn ref_id(&self) -> usize {
        self.0 as usize
    }
    /// One more or one less that holds it, for memory handed out by address.
    pub(crate) fn hold(at: usize) {
        std::mem::forget(std::mem::ManuallyDrop::new(Arr(at as *mut T)).clone())
    }
    pub(crate) fn let_go(at: usize) {
        drop(Arr(at as *mut T))
    }
}
impl<T> Arr<crate::Ref<T>> {
    /// As an array of a class they all extend.
    pub fn up_to<U>(&self) -> &Arr<crate::Ref<U>> {
        unsafe { &*(self as *const Self as *const Arr<crate::Ref<U>>) }
    }
}
impl<T: Clone> Arr<T> {
    pub fn copy(&self) -> Arr<T> {
        Arr::make(self.len(), |i| self[i].clone())
    }
    pub fn copy_of(&self, n: i32) -> Arr<T>
    where
        T: Default,
    {
        self.copy_of_range(0, n)
    }
    pub fn copy_of_range(&self, from: i32, to: i32) -> Arr<T>
    where
        T: Default,
    {
        let l = self.len();
        Arr::make(to - from, |i| if from + i < l { self[from + i].clone() } else { T::default() })
    }
    pub fn fill(&self, v: T) {
        for i in 0..self.len() {
            self.set(i, v.clone())
        }
    }
    pub fn fill_range(&self, from: i32, to: i32, v: T) {
        for i in from..to {
            self.set(i, v.clone())
        }
    }
    /// System.arraycopy, also within one array.
    pub fn copy_to(&self, from: i32, to: &Arr<T>, at: i32, n: i32) {
        if from < 0 || at < 0 || n < 0 || from + n > self.len() || at + n > to.len() {
            fail(crate::ex::Kind::Index, &format!("copy {from}..{} of {} to {at} of {}", from + n, self.len(), to.len()))
        }
        if self.0 == to.0 && from < at {
            for i in (0..n).rev() {
                to.set(at + i, self[from + i].clone())
            }
        } else {
            for i in 0..n {
                to.set(at + i, self[from + i].clone())
            }
        }
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.slice().to_vec()
    }
}
impl<T: Key> Arr<T> {
    /// Arrays.equals
    pub fn equals(&self, o: &Arr<T>) -> bool {
        self.0 == o.0 || !self.is_null() && !o.is_null() && self.len() == o.len() && (0..self.len()).all(|i| self[i].same(&o[i]))
    }
    /// Arrays.hashCode
    pub fn hash_code(&self) -> i32 {
        if self.is_null() { 0 } else { self.slice().iter().fold(1i32, |h, v| h.wrapping_mul(31).wrapping_add(v.hash())) }
    }
    /// Arrays.compare
    pub fn compare(&self, o: &Arr<T>) -> i32 {
        for i in 0..self.len().min(o.len()) {
            let c = self[i].order(&o[i]);
            if c != 0 {
                return c;
            }
        }
        self.len() - o.len()
    }
    /// The last one first, in place.
    pub fn reverse(&self) {
        unsafe { self.slice_mut() }.reverse()
    }
    pub fn sort(&self) {
        unsafe { self.slice_mut() }.sort_by(|a, b| a.order(b).cmp(&0));
    }
    pub fn sort_range(&self, from: i32, to: i32) {
        (unsafe { self.slice_mut() })[from as usize..to as usize].sort_by(|a, b| a.order(b).cmp(&0));
    }
    /// Arrays.sort with an order of one's own
    pub fn sort_by(&self, f: impl Fn(&T, &T) -> i32) {
        let mut l = self.to_vec();
        l.sort_by(|a, b| f(a, b).cmp(&0));
        for (i, v) in l.into_iter().enumerate() {
            self.set(i as i32, v)
        }
    }
    /// Arrays.equals, where either may be nothing
    pub fn same_all(a: &Arr<T>, b: &Arr<T>) -> bool {
        a.equals(b)
    }
    /// Arrays.mismatch of two parts
    pub fn mismatch(&self, from: i32, to: i32, o: &Arr<T>, at: i32, end: i32) -> i32 {
        let (a, b) = (&self.slice()[from as usize..to as usize], &o.slice()[at as usize..end as usize]);
        a.iter().zip(b).position(|(a, b)| !a.same(b)).map_or(if a.len() == b.len() { -1 } else { a.len().min(b.len()) as i32 }, |i| i as i32)
    }
    /// Arrays.binarySearch
    pub fn binary_search(&self, v: T) -> i32 {
        match self.slice().binary_search_by(|q| q.order(&v).cmp(&0)) {
            Ok(i) => i as i32,
            Err(i) => -(i as i32) - 1,
        }
    }
}
macro_rules! change {
    ($($n:ident $t:ident $o:tt),*) => { $(
        impl<T: Copy + std::ops::$t<Output = T>> Arr<T> {
            #[inline]
            pub fn $n(&self, i: i32, v: T) {
                let p = self.at(i);
                unsafe { *p = *p $o v }
            }
        }
    )* };
}
change!(add Add +, sub Sub -, mul Mul *, div Div /, or BitOr |, and BitAnd &, xor BitXor ^);
impl<T: Copy + std::ops::Add<Output = T> + crate::num::One> Arr<T> {
    pub fn inc(&self, i: i32) -> T {
        let p = self.at(i);
        unsafe {
            let o = *p;
            *p = o + T::ONE;
            o
        }
    }
}
impl<T: Copy + std::ops::Sub<Output = T> + crate::num::One> Arr<T> {
    pub fn dec(&self, i: i32) -> T {
        let p = self.at(i);
        unsafe {
            let o = *p;
            *p = o - T::ONE;
            o
        }
    }
}
impl<T> Index<i32> for Arr<T> {
    type Output = T;
    #[inline]
    fn index(&self, i: i32) -> &T {
        unsafe { &*self.at(i) }
    }
}
impl<T> Clone for Arr<T> {
    #[inline]
    fn clone(&self) -> Self {
        if !self.0.is_null() {
            self.head().count.fetch_add(1, Relaxed);
        }
        Arr(self.0)
    }
}
impl<T> Drop for Arr<T> {
    #[inline]
    fn drop(&mut self) {
        if !self.0.is_null() && self.head().count.fetch_sub(1, Release) == 1 {
            fence(Acquire);
            unsafe {
                let n = self.head().len as usize;
                crate::census::count(std::any::type_name::<Arr<T>>(), -1, layout::<T>(n).size());
                crate::heap::array(layout::<T>(n).size(), false);
                if std::mem::needs_drop::<T>() {
                    std::ptr::drop_in_place(std::ptr::slice_from_raw_parts_mut(self.0, n));
                }
                dealloc((self.0 as *mut u8).sub(16), layout::<T>(n));
            }
        }
    }
}
impl<T> Default for Arr<T> {
    fn default() -> Self {
        Arr::NULL
    }
}
impl<T> PartialEq for Arr<T> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
/// Arrays.deepHashCode
pub trait Deep {
    fn deep(&self) -> i32;
}
macro_rules! flat { ($($t:ty),*) => { $(impl Deep for $t { fn deep(&self) -> i32 { Key::hash(self) } })* }; }
flat!(i8, i16, u16, i32, i64, f32, f64, bool, crate::Str);
impl<T: Deep> Deep for Arr<T> {
    fn deep(&self) -> i32 {
        self.hash_deep()
    }
}
impl<T: Deep> Arr<T> {
    pub fn hash_deep(&self) -> i32 {
        if self.is_null() { 0 } else { self.slice().iter().fold(1i32, |h, v| crate::key::mix(h, v.deep())) }
    }
}
impl<T: Clone> IntoIterator for &Arr<T> {
    type Item = T;
    type IntoIter = ArrIter<T>;
    fn into_iter(self) -> ArrIter<T> {
        self.iter()
    }
}
impl<T: crate::Say> crate::Say for Arr<T> {
    fn say_to(&self, to: &mut String) {
        if self.is_null() {
            return to.push_str("null");
        }
        to.push('[');
        for (i, v) in self.slice().iter().enumerate() {
            if i > 0 {
                to.push_str(", ")
            }
            v.say_to(to)
        }
        to.push(']')
    }
}
pub struct ArrIter<T> {
    a: Arr<T>,
    i: i32,
}
impl<T: Clone> Iterator for ArrIter<T> {
    type Item = T;
    #[inline]
    fn next(&mut self) -> Option<T> {
        (self.i < self.a.len()).then(|| {
            self.i += 1;
            self.a[self.i - 1].clone()
        })
    }
}
/// `arr![1, 2, 3]`: a new array with these values.
#[macro_export]
macro_rules! arr {
    () => { $crate::Arr::from_vec(Vec::new()) };
    ($($v:expr),+ $(,)?) => { $crate::Arr::of([$($v),+]) };
}
/// `grid![f64; 3, 4]`: a new array of three new arrays of four.
#[macro_export]
macro_rules! grid {
    ($t:ty; $n:expr) => { $crate::Arr::<$t>::new($n) };
    ($t:ty; $n:expr, $($m:expr),+) => {{ let n = $n; $crate::Arr::make(n, |_| $crate::grid![$t; $($m),+]) }};
}

impl Arr<i8> {
    /// The same bytes without a sign.
    pub fn as_u8(&self) -> &[u8] {
        let s = self.slice();
        unsafe { std::slice::from_raw_parts(s.as_ptr() as *const u8, s.len()) }
    }
}
