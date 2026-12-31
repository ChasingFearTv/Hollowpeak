//! Shared objects: counted pointers, cells and functions.
use crate::text::Str;
use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::cell::UnsafeCell;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*, fence};

/// What is known about a kind of object at run time.
pub struct Class {
    pub id: u32,
    pub name: &'static str,
    /// Numbers of the classes it extends.
    pub above: &'static [u32],
}
/// Everything that can lie behind a `Ref`. The default is the state before the constructor has run.
pub trait Obj: Default + 'static {
    const CLASS: Class;
    /// Such objects end up in rings that hold themselves, see cycles.rs.
    const WATCHED: bool = false;
    /// 1: a whole world hangs on it, 2: the whole game.
    const WALL: u8 = 0;
    /// Shows all pointers it holds. What it leaves out only makes objects stay.
    fn trace_(&self, _to: &mut crate::cycles::Trace) {}
    /// Equality and hash by value, for records. Others are only equal to themselves.
    fn same_(&self, _o: &Self) -> Option<bool> {
        None
    }
    fn hash_(&self) -> Option<i32> {
        None
    }
    fn say_(&self) -> Option<Str> {
        None
    }
}

pub(crate) struct Info {
    pub class: Class,
    pub wall: u8,
    pub trace: unsafe fn(*const u8, &mut crate::cycles::Trace),
    /// Lets go of all it holds, and is as before its constructor ran.
    pub clear: unsafe fn(*mut u8),
    layout: Layout,
    at: usize,
    drop: unsafe fn(*mut u8),
    same: unsafe fn(*const u8, *const u8) -> Option<bool>,
    hash: unsafe fn(*const u8) -> Option<i32>,
    say: unsafe fn(*const u8) -> Option<Str>,
}
struct Of<T>(PhantomData<T>);
impl<T: Obj> Of<T> {
    const INFO: Info = Info {
        class: T::CLASS,
        wall: crate::cycles::high::<T>(),
        trace: |p, to| unsafe { (*(p as *const T)).trace_(to) },
        clear: |p| unsafe { drop(std::ptr::replace(p as *mut T, T::default())) },
        layout: match Layout::from_size_align(16 + size_of::<T>(), 16) {
            Ok(l) => l,
            Err(_) => panic!(),
        },
        at: 16,
        drop: |p| unsafe {
            crate::census::count(std::any::type_name::<T>(), -1, 16 + size_of::<T>());
            if T::WATCHED {
                crate::cycles::unwatch(p as usize)
            }
            std::ptr::drop_in_place(p as *mut T)
        },
        same: |a, b| unsafe { (*(a as *const T)).same_(&*(b as *const T)) },
        hash: |a| unsafe { (*(a as *const T)).hash_() },
        say: |a| unsafe { (*(a as *const T)).say_() },
    };
}
#[repr(C)]
struct Head {
    info: &'static Info,
    count: AtomicU32,
    /// Somebody wants to know when it goes, see `when_gone`.
    told: AtomicU32,
}
/// A pointer to a shared object, or to nothing. Asking nothing for something ends in a `NullPointer`.
#[repr(transparent)]
pub struct Ref<T>(*const T);
// The game hands objects from thread to thread the way it always did; what more than one thread changes at a time lies in a `Vol` or behind a lock.
unsafe impl<T> Send for Ref<T> {}
unsafe impl<T> Sync for Ref<T> {}

#[cold]
#[inline(never)]
pub fn null() -> ! {
    crate::ex::fail(crate::ex::Kind::NullPointer, "null")
}

impl<T> Ref<T> {
    pub const NULL: Ref<T> = Ref(std::ptr::null());
    #[inline]
    fn head(&self) -> &Head {
        unsafe { &*((self.0 as *const u8).sub(16) as *const Head) }
    }
    #[inline]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    /// The same object, whatever class the pointers are of.
    #[inline]
    pub fn same_as<U>(&self, o: &Ref<U>) -> bool {
        std::ptr::addr_eq(self.0, o.0)
    }
    pub fn ref_id(&self) -> usize {
        self.0 as usize
    }
    /// As one of the classes it extends. Their fields come first, so the pointer stays the same.
    #[inline]
    pub fn up_to<U>(&self) -> &Ref<U> {
        unsafe { &*(self as *const Ref<T> as *const Ref<U>) }
    }
    pub fn class_of(&self) -> &'static Class {
        if self.is_null() {
            null()
        }
        &self.head().info.class
    }
    #[inline]
    pub fn is_a<U: Obj>(&self) -> bool {
        !self.is_null() && {
            let c = &self.head().info.class;
            c.id == U::CLASS.id || c.above.contains(&U::CLASS.id)
        }
    }
    /// As a class that extends this one; fails when it is none.
    pub fn down_to<U: Obj>(&self) -> Ref<U> {
        if self.is_null() {
            return Ref::NULL;
        }
        if !self.is_a::<U>() {
            crate::ex::fail(crate::ex::Kind::ClassCast, &format!("{} is no {}", self.class_of().name, U::CLASS.name))
        }
        self.up_to::<U>().clone()
    }
    /// Is it of this class? Then it is kept there under its own name.
    pub fn bind_to<U: Obj>(&self, to: &mut Ref<U>) -> bool {
        let yes = self.is_a::<U>();
        if yes {
            *to = self.up_to::<U>().clone();
        }
        yes
    }
    pub fn holders(&self) -> u32 {
        if self.is_null() { 0 } else { self.head().count.load(Relaxed) }
    }
    /// The pointer to an object that is known by reference only. All objects lie behind pointers, so there is one.
    #[inline]
    pub unsafe fn of(t: &T) -> Ref<T> {
        let r = Ref(t as *const T);
        r.head().count.fetch_add(1, Relaxed);
        #[cfg(feature = "census")]
        crate::census::hands::taken(r.head().info.class.name);
        r
    }
}
impl<T: Obj> Ref<T> {
    pub fn alloc() -> Ref<T> {
        unsafe {
            let info: &'static Info = const { &Of::<T>::INFO };
            let p = alloc(info.layout);
            if p.is_null() {
                handle_alloc_error(info.layout)
            }
            (p as *mut Head).write(Head { info, count: AtomicU32::new(1), told: AtomicU32::new(0) });
            crate::census::count(std::any::type_name::<T>(), 1, info.layout.size());
            let v = p.add(info.at) as *mut T;
            v.write(T::default());
            if T::WATCHED {
                crate::cycles::watch(v as usize)
            }
            Ref(v)
        }
    }
    /// An object that is complete already: records are.
    pub fn new(t: T) -> Ref<T> {
        unsafe {
            let info: &'static Info = const { &Of::<T>::INFO };
            let p = alloc(info.layout);
            if p.is_null() {
                handle_alloc_error(info.layout)
            }
            (p as *mut Head).write(Head { info, count: AtomicU32::new(1), told: AtomicU32::new(0) });
            crate::census::count(std::any::type_name::<T>(), 1, info.layout.size());
            let v = p.add(info.at) as *mut T;
            v.write(t);
            Ref(v)
        }
    }
}
/// The pointer to an object, from inside of its own methods.
#[inline]
pub fn me<T: Obj>(t: &T) -> Ref<T> {
    unsafe { Ref::of(t) }
}
/// The object as one of the classes that extend this one, if it is.
#[inline]
pub fn under<T: Obj, U: Obj>(t: &T) -> Option<&U> {
    unsafe {
        let c = &(*((t as *const T as *const u8).sub(16) as *const Head)).info.class;
        (c.id == U::CLASS.id || c.above.contains(&U::CLASS.id)).then(|| &*(t as *const T as *const U))
    }
}
type Told = std::sync::Mutex<std::collections::HashMap<usize, Vec<Fun<dyn Fn()>>>>;
static TOLD: std::sync::LazyLock<Told> = std::sync::LazyLock::new(Default::default);
/// Runs this once nobody holds the object any more.
pub fn when_gone(o: &impl Held, f: &Fun<dyn Fn()>) {
    let o = o.held();
    TOLD.lock().unwrap().entry(o.ref_id()).or_default().push(f.clone());
    o.head().told.store(1, Release);
}
/// What can be waited for with `when_gone`.
pub trait Held {
    fn held(&self) -> Ref<Blank>;
}
impl<T> Held for Ref<T> {
    fn held(&self) -> Ref<Blank> {
        self.up_to::<Blank>().clone()
    }
}
impl Held for crate::Any {
    fn held(&self) -> Ref<Blank> {
        self.object()
    }
}
/// Points to an object without keeping it.
pub struct WeakIn(std::sync::Mutex<usize>);
/// What a `Weak` can point to.
pub trait Weakly: Default {
    fn object(&self) -> Ref<Blank>;
    fn from_object(o: Ref<Blank>) -> Self;
}
#[derive(Default)]
pub struct Blank;
impl Obj for Blank {
    const CLASS: Class = Class { id: u32::MAX - 20, name: "java.lang.Object", above: &[] };
}
impl<T> Weakly for Ref<T> {
    fn object(&self) -> Ref<Blank> {
        self.up_to::<Blank>().clone()
    }
    fn from_object(o: Ref<Blank>) -> Self {
        o.up_to::<T>().clone()
    }
}
pub struct Weak<T>(Option<Arc<WeakIn>>, PhantomData<T>);
unsafe impl<T> Send for Weak<T> {}
unsafe impl<T> Sync for Weak<T> {}
impl<T> Clone for Weak<T> {
    fn clone(&self) -> Self {
        Weak(self.0.clone(), PhantomData)
    }
}
impl<T> Default for Weak<T> {
    fn default() -> Self {
        Weak(None, PhantomData)
    }
}
impl<T> PartialEq for Weak<T> {
    fn eq(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl<T: Weakly> Weak<T> {
    pub const NULL: Weak<T> = Weak(None, PhantomData);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    pub fn of(t: &T) -> Weak<T> {
        let o = t.object();
        let w = Arc::new(WeakIn(std::sync::Mutex::new(o.ref_id())));
        if !o.is_null() {
            let q = w.clone();
            when_gone(&o, &crate::fun!(move || *q.0.lock().unwrap() = 0));
        }
        Weak(Some(w), PhantomData)
    }
    /// The object, or null once it has gone.
    pub fn get(&self) -> T {
        let Some(w) = &self.0 else { null() };
        let at = w.0.lock().unwrap();
        if *at == 0 {
            return T::default();
        }
        let r = std::mem::ManuallyDrop::new(Ref(*at as *const Blank));
        let c = &r.head().count;
        let mut n = c.load(Relaxed);
        loop {
            // it is just going away: whoever frees it waits for this lock
            if n == 0 || n >= 1 << 29 {
                return T::default();
            }
            match c.compare_exchange_weak(n, n + 1, Acquire, Relaxed) {
                Ok(_) => return T::from_object(std::mem::ManuallyDrop::into_inner(r)),
                Err(m) => n = m,
            }
        }
    }
    pub fn is(&self, t: &T) -> bool {
        self.0.as_ref().is_some_and(|w| *w.0.lock().unwrap() == t.object().ref_id())
    }
}

/// What was overwritten goes away a little later: another thread may just be copying the pointer to it. The game reads this way in many places, and with
/// Java's memory that was always safe.
struct Late(UnsafeCell<Vec<(unsafe fn(*mut u8), [usize; 4])>>);
impl Late {
    const MOST: usize = 2048;
    unsafe fn clear(&self, keep: usize) {
        unsafe {
            let all = &mut *self.0.get();
            if all.len() <= keep {
                return;
            }
            let n = all.len() - keep;
            let old: Vec<_> = all.drain(..n).collect();
            for (f, mut v) in old {
                f(v.as_mut_ptr() as *mut u8)
            }
        }
    }
}
impl Drop for Late {
    fn drop(&mut self) {
        unsafe { self.clear(0) }
    }
}
thread_local!(static LATE: Late = const { Late(UnsafeCell::new(Vec::new())) });
#[inline]
pub fn late<T>(old: T) {
    if !std::mem::needs_drop::<T>() || size_of::<T>() > 32 || align_of::<T>() > 8 {
        return;
    }
    later(old)
}
fn later<T>(old: T) {
    let old = std::mem::ManuallyDrop::new(old);
    let mut v = [0usize; 4];
    unsafe {
        std::ptr::copy_nonoverlapping(&*old as *const T as *const u8, v.as_mut_ptr() as *mut u8, size_of::<T>());
        // nothing is most common
        if v == [0; 4] {
            return drop(std::mem::ManuallyDrop::into_inner(old));
        }
        let gone: unsafe fn(*mut u8) = |p| std::ptr::drop_in_place(p as *mut T);
        if LATE
            .try_with(|l| {
                (*l.0.get()).push((gone, v));
                if (*l.0.get()).len() > Late::MOST {
                    l.clear(Late::MOST / 2)
                }
            })
            .is_err()
        {
            drop(std::mem::ManuallyDrop::into_inner(old))
        }
    }
}
/// Lets go of everything this thread has overwritten so far.
pub fn settle() {
    let _ = LATE.try_with(|l| unsafe { l.clear(0) });
}
impl<T> Clone for Ref<T> {
    #[inline]
    fn clone(&self) -> Self {
        if !self.0.is_null() {
            self.head().count.fetch_add(1, Relaxed);
            #[cfg(feature = "census")]
            crate::census::hands::taken(self.head().info.class.name);
        }
        Ref(self.0)
    }
}
impl<T> Drop for Ref<T> {
    #[inline]
    fn drop(&mut self) {
        if !self.0.is_null() && self.head().count.fetch_sub(1, Release) == 1 {
            fence(Acquire);
            unsafe { free(self.0 as *mut u8) }
        }
    }
}
unsafe fn head_of<'a>(at: usize) -> &'a Head {
    unsafe { &*((at - 16) as *const Head) }
}
pub(crate) unsafe fn info(at: usize) -> &'static Info {
    unsafe { head_of(at).info }
}
pub(crate) unsafe fn held(at: usize) -> u32 {
    unsafe { head_of(at).count.load(Relaxed) }
}
pub(crate) unsafe fn keep(at: usize) {
    unsafe { head_of(at).count.fetch_add(1, Relaxed) };
}
pub(crate) unsafe fn let_go(at: usize) {
    drop(Ref::<Blank>(at as *const Blank))
}
#[cold]
#[inline(never)]
unsafe fn free(v: *mut u8) {
    unsafe {
        let p = v.sub(16);
        let info = (*(p as *const Head)).info;
        if (*(p as *const Head)).told.load(Acquire) != 0 {
            let l = TOLD.lock().unwrap().remove(&(v as usize));
            for f in l.into_iter().flatten() {
                f()
            }
        }
        // whoever makes a pointer to it while it goes away must not free it once more
        (*(p as *const Head)).count.store(1 << 30, Relaxed);
        (info.drop)(v);
        dealloc(p, info.layout);
    }
}
impl<T> Deref for Ref<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        if self.0.is_null() {
            null()
        }
        unsafe { &*self.0 }
    }
}
impl<T> Default for Ref<T> {
    fn default() -> Self {
        Ref::NULL
    }
}
/// The same object, not one that looks the same: see `equals`.
impl<T> PartialEq for Ref<T> {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> Eq for Ref<T> {}
impl<T> Ref<T> {
    pub fn equals(&self, o: &Ref<T>) -> bool {
        if self.0 == o.0 {
            return true;
        }
        if self.is_null() || o.is_null() || self.class_of().id != o.class_of().id {
            return false;
        }
        unsafe { (self.head().info.same)(self.0 as *const u8, o.0 as *const u8) }.unwrap_or(false)
    }
    pub fn hash_code(&self) -> i32 {
        if self.is_null() {
            return 0;
        }
        unsafe { (self.head().info.hash)(self.0 as *const u8) }.unwrap_or((((self.0 as usize) >> 4) as u32).wrapping_mul(0x9E3779B1) as i32 >> 7 & 0x1FFFFFF)
    }
    pub fn to_str(&self) -> Str {
        if self.is_null() {
            return Str::lit("null");
        }
        unsafe { (self.head().info.say)(self.0 as *const u8) }.unwrap_or_else(|| Str::from(format!("{}@{:x}", self.class_of().name, self.0 as usize)))
    }
}
impl<T> fmt::Debug for Ref<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.to_str().as_str())
    }
}

/// A value that changes. Reading gives a copy.
#[repr(transparent)]
pub struct Var<T>(UnsafeCell<T>);
unsafe impl<T> Send for Var<T> {}
unsafe impl<T> Sync for Var<T> {}
impl<T: Default> Default for Var<T> {
    fn default() -> Self {
        Var(UnsafeCell::new(T::default()))
    }
}
impl<T: Clone> Clone for Var<T> {
    fn clone(&self) -> Self {
        Var::new(self.get())
    }
}
impl<T> Var<T> {
    pub const fn new(v: T) -> Self {
        Var(UnsafeCell::new(v))
    }
    #[inline]
    pub fn set(&self, v: T) {
        late(unsafe { std::ptr::replace(self.0.get(), v) })
    }
    /// Sets it and gives the new value, for assignments inside of expressions.
    #[inline]
    pub fn put(&self, v: T) -> T
    where
        T: Clone,
    {
        self.set(v.clone());
        v
    }
    /// A look at it, for as long as nothing else is called.
    #[inline]
    pub fn peek(&self) -> &T {
        unsafe { &*self.0.get() }
    }
    pub fn as_ptr(&self) -> *mut T {
        self.0.get()
    }
}
impl<T: Clone> Var<T> {
    #[inline]
    pub fn get(&self) -> T {
        unsafe { (*self.0.get()).clone() }
    }
}
macro_rules! change {
    ($($n:ident $t:ident $o:tt),*) => { $(
        impl<T: Copy + std::ops::$t<Output = T>> Var<T> {
            #[inline]
            pub fn $n(&self, v: T) {
                unsafe { *self.0.get() = *self.0.get() $o v }
            }
        }
    )* };
}
change!(add Add +, sub Sub -, mul Mul *, div Div /, or BitOr |, and BitAnd &, xor BitXor ^);
impl<T: Copy + std::ops::Add<Output = T> + crate::num::One> Var<T> {
    /// v++ where its old value is used
    #[inline]
    pub fn inc(&self) -> T {
        let old = self.get();
        self.set(old + T::ONE);
        old
    }
}
impl<T: Copy + std::ops::Sub<Output = T> + crate::num::One> Var<T> {
    /// v-- where its old value is used
    #[inline]
    pub fn dec(&self) -> T {
        let old = self.get();
        self.set(old - T::ONE);
        old
    }
}

/// A value the constructor sets once. It reads like the value itself.
#[repr(transparent)]
pub struct Fin<T>(UnsafeCell<T>);
unsafe impl<T> Send for Fin<T> {}
unsafe impl<T> Sync for Fin<T> {}
impl<T: Default> Default for Fin<T> {
    fn default() -> Self {
        Fin(UnsafeCell::new(T::default()))
    }
}
impl<T> Fin<T> {
    pub const fn new(v: T) -> Self {
        Fin(UnsafeCell::new(v))
    }
    /// Only for constructors. Not a method, so that it never hides one of the value.
    #[inline]
    pub fn init(f: &Fin<T>, v: T) {
        unsafe { *f.0.get() = v }
    }
}
impl<T: Copy> Fin<T> {
    #[inline]
    pub fn get(&self) -> T {
        unsafe { *self.0.get() }
    }
}
impl<T> Deref for Fin<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        unsafe { &*self.0.get() }
    }
}

impl<T: PartialEq> PartialEq<T> for Fin<T> {
    #[inline]
    fn eq(&self, o: &T) -> bool {
        **self == *o
    }
}
impl<T: PartialEq> PartialEq for Fin<T> {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        **self == **o
    }
}
impl<'a, T> IntoIterator for &'a Fin<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        (**self).into_iter()
    }
}
impl<T: crate::text::Parted> crate::text::Parted for Fin<T> {
    fn part(&self) -> crate::text::Part {
        (**self).part()
    }
}
impl<T: crate::Say> crate::Say for Fin<T> {
    fn say_to(&self, to: &mut String) {
        (**self).say_to(to)
    }
}
macro_rules! same_as_fin { ($([$($g:tt)*] $t:ty),* $(,)?) => { $(impl<$($g)*> PartialEq<Fin<$t>> for $t {
    #[inline]
    fn eq(&self, o: &Fin<$t>) -> bool { *self == **o }
})* } }
same_as_fin!([T] Ref<T>, [T: 'static] crate::Arr<T>, [] crate::Any, [] Str, [] crate::threads::Thread, [T: ?Sized] Fun<T>, [T] crate::List<T>, [K, V] crate::Map<K, V>);

/// A value that one thread writes while another reads.
pub struct Vol<T> {
    lock: AtomicBool,
    v: UnsafeCell<T>,
}
unsafe impl<T> Send for Vol<T> {}
unsafe impl<T> Sync for Vol<T> {}
impl<T: Default> Default for Vol<T> {
    fn default() -> Self {
        Vol { lock: AtomicBool::new(false), v: UnsafeCell::new(T::default()) }
    }
}
impl<T: Clone> Vol<T> {
    pub fn see(&self, to: &mut crate::cycles::Trace) {
        self.with(|v| crate::cycles::see(v, to))
    }
    #[inline]
    fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut n = 0;
        while self.lock.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
            n += 1;
            if n > 200 { std::thread::yield_now() } else { std::hint::spin_loop() }
        }
        let r = f(unsafe { &mut *self.v.get() });
        self.lock.store(false, Release);
        r
    }
    #[inline]
    pub fn get(&self) -> T {
        self.with(|v| v.clone())
    }
    #[inline]
    pub fn set(&self, n: T) {
        let old = self.with(|v| std::mem::replace(v, n));
        drop(old);
    }
    pub fn put(&self, n: T) -> T {
        self.set(n.clone());
        n
    }
}
macro_rules! change_vol {
    ($($n:ident $t:ident $o:tt),*) => { $(
        impl<T: Copy + std::ops::$t<Output = T>> Vol<T> {
            pub fn $n(&self, n: T) {
                self.with(|v| *v = *v $o n)
            }
        }
    )* };
}
change_vol!(add Add +, sub Sub -, or BitOr |, and BitAnd &);
impl<T: Copy + std::ops::Add<Output = T> + crate::num::One> Vol<T> {
    pub fn inc(&self) -> T {
        self.with(|v| {
            let o = *v;
            *v = o + T::ONE;
            o
        })
    }
}

/// A function, or something that answers to several calls, or nothing.
pub struct Fun<T: ?Sized>(Option<Arc<T>>);
unsafe impl<T: ?Sized> Send for Fun<T> {}
unsafe impl<T: ?Sized> Sync for Fun<T> {}
impl<T: ?Sized> Fun<T> {
    pub const NULL: Fun<T> = Fun(None);
    pub fn of(a: Arc<T>) -> Fun<T> {
        Fun(Some(a))
    }
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    pub(crate) fn counted(&self) -> Option<&Arc<T>> {
        self.0.as_ref()
    }
}
impl<T: ?Sized> Clone for Fun<T> {
    fn clone(&self) -> Self {
        Fun(self.0.clone())
    }
}
impl<T: ?Sized> Default for Fun<T> {
    fn default() -> Self {
        Fun(None)
    }
}
impl<T: ?Sized> Deref for Fun<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        match &self.0 {
            Some(a) => a,
            None => null(),
        }
    }
}
impl<T: ?Sized> PartialEq for Fun<T> {
    fn eq(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b)),
            _ => false,
        }
    }
}
/// `fun!(|x| ...)`: a function that can be kept.
#[macro_export]
macro_rules! fun {
    ($f:expr) => {
        $crate::Fun::of(std::sync::Arc::new($f))
    };
}

/// What a class keeps for all its objects: made when somebody first asks, by one thread, while that thread may already look at it.
pub struct Statics<T> {
    state: AtomicU32,
    v: UnsafeCell<Option<T>>,
}
unsafe impl<T> Sync for Statics<T> {}
impl<T: Default> Statics<T> {
    pub const fn new() -> Self {
        Statics { state: AtomicU32::new(0), v: UnsafeCell::new(None) }
    }
    #[inline]
    pub fn get(&'static self, init: fn(&'static T)) -> &'static T {
        if self.state.load(Acquire) != 2 {
            self.first(init);
        }
        unsafe { (*self.v.get()).as_ref().unwrap_unchecked() }
    }
    #[cold]
    #[inline(never)]
    fn first(&'static self, init: fn(&'static T)) {
        thread_local!(static MINE: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) });
        let me = self as *const Self as usize;
        loop {
            match self.state.compare_exchange(0, 1, AcqRel, Acquire) {
                Ok(_) => break,
                Err(2) => return,
                Err(_) if MINE.with(|m| m.borrow().contains(&me)) => return,
                Err(_) => std::thread::sleep(std::time::Duration::from_micros(50)),
            }
        }
        unsafe { *self.v.get() = Some(T::default()) };
        MINE.with(|m| m.borrow_mut().push(me));
        init(unsafe { (*self.v.get()).as_ref().unwrap() });
        MINE.with(|m| m.borrow_mut().retain(|&q| q != me));
        self.state.store(2, Release);
    }
}
impl<T: Default> Default for Statics<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// What the kinds of an enumeration know, one after the other.
pub struct Kinds<E, D> {
    data: Var<Vec<D>>,
    all: Var<crate::Arr<E>>,
}
impl<E, D> Default for Kinds<E, D> {
    fn default() -> Self {
        Kinds { data: Var::new(Vec::new()), all: Var::new(crate::Arr::NULL) }
    }
}
impl<E, D: Default> Kinds<E, D> {
    pub fn make(&self, n: i32, e: fn(i16) -> E) {
        self.data.set((0..n).map(|_| D::default()).collect());
        self.all.set(crate::Arr::make(n, |i| e(i as i16)))
    }
    #[inline]
    pub fn get(&self, i: i16) -> &D {
        match self.data.peek().get(i as usize) {
            Some(d) => d,
            None => null(),
        }
    }
    pub fn all(&self) -> crate::Arr<E> {
        self.all.peek().clone()
    }
}
/// Everything an enumeration can do: `kinds!(Name, NameData, NameStatics, "java.name", ["A", "B"])`.
#[macro_export]
macro_rules! kinds {
    ($n:ident, $d:ident, $s:ident, $java:expr, [$($k:expr),*]) => {
        #[allow(dead_code)]
        impl $n {
            pub const NULL: $n = $n(-1);
            const NAMES: &'static [&'static str] = &[$($k),*];
            #[inline]
            pub fn is_null(&self) -> bool { self.0 < 0 }
            #[inline]
            pub fn ordinal(&self) -> i32 { if self.0 < 0 { $crate::shared::null() } self.0 as i32 }
            pub fn name(&self) -> $crate::Str { if self.0 < 0 { $crate::shared::null() } $crate::Str::lit(Self::NAMES[self.0 as usize]) }
            pub fn to_str(&self) -> $crate::Str { if self.0 < 0 { $crate::Str::lit("null") } else { self.name() } }
            pub fn values() -> $crate::Arr<$n> { Self::st().all.all() }
            pub fn value_of(s: &$crate::Str) -> $n {
                match Self::NAMES.iter().position(|q| *q == s.as_str()) {
                    Some(i) => $n(i as i16),
                    None => $crate::fail($crate::ExKind::IllegalArgument, &format!("No enum constant {}.{}", $java, s)),
                }
            }
        }
        impl PartialEq<$crate::Fin<$n>> for $n { #[inline] fn eq(&self, o: &$crate::Fin<$n>) -> bool { self.0 == (**o).0 } }
        impl Default for $n { #[inline] fn default() -> Self { $n(-1) } }
        impl std::ops::Deref for $n { type Target = $d; #[inline] fn deref(&self) -> &$d { $n::st().all.get(self.0) } }
        impl $crate::Key for $n {
            #[inline] fn hash(&self) -> i32 { self.0 as i32 }
            #[inline] fn same(&self, o: &Self) -> bool { self.0 == o.0 }
            #[inline] fn order(&self, o: &Self) -> i32 { self.ordinal() - o.ordinal() }
        }
        impl $crate::Say for $n { fn say_to(&self, to: &mut String) { to.push_str(self.to_str().as_str()) } }
        impl $crate::text::Parted for $n { fn part(&self) -> $crate::text::Part { $crate::text::Part::Text(self.to_str().as_str().into()) } }
        impl $crate::list::Null for $n { type Or = $n; fn some(self) -> $n { self } fn none() -> $n { $n(-1) } }
        impl $crate::any::Thing for $n {
            fn wrap(self) -> $crate::any::Any { if self.0 < 0 { $crate::any::Any::NULL } else { $crate::any::Any::kind(self.0, std::any::TypeId::of::<$n>(), Self::NAMES) } }
            fn unwrap(a: &$crate::any::Any) -> Option<$n> { a.as_kind(std::any::TypeId::of::<$n>()).map($n) }
            fn absent() -> $n { $n(-1) }
        }
    };
}
