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
    /// Equality and hash by value, for records. Others are only equal to themselves.
    fn same(&self, _o: &Self) -> Option<bool> {
        None
    }
    fn hash(&self) -> Option<i32> {
        None
    }
    fn say(&self) -> Option<Str> {
        None
    }
}

struct Info {
    class: Class,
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
        layout: match Layout::from_size_align(16 + size_of::<T>(), 16) {
            Ok(l) => l,
            Err(_) => panic!(),
        },
        at: 16,
        drop: |p| unsafe { std::ptr::drop_in_place(p as *mut T) },
        same: |a, b| unsafe { (*(a as *const T)).same(&*(b as *const T)) },
        hash: |a| unsafe { (*(a as *const T)).hash() },
        say: |a| unsafe { (*(a as *const T)).say() },
    };
}
#[repr(C)]
struct Head {
    info: &'static Info,
    count: AtomicU32,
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
    pub fn is<U>(&self, o: &Ref<U>) -> bool {
        std::ptr::addr_eq(self.0, o.0)
    }
    pub fn id(&self) -> usize {
        self.0 as usize
    }
    /// As one of the classes it extends. Their fields come first, so the pointer stays the same.
    #[inline]
    pub fn up<U>(&self) -> &Ref<U> {
        unsafe { &*(self as *const Ref<T> as *const Ref<U>) }
    }
    pub fn class(&self) -> &'static Class {
        if self.is_null() {
            null()
        }
        &self.head().info.class
    }
    #[inline]
    pub fn a<U: Obj>(&self) -> bool {
        !self.is_null() && {
            let c = &self.head().info.class;
            c.id == U::CLASS.id || c.above.contains(&U::CLASS.id)
        }
    }
    /// As a class that extends this one; fails when it is none.
    pub fn down<U: Obj>(&self) -> Ref<U> {
        if self.is_null() {
            return Ref::NULL;
        }
        if !self.a::<U>() {
            crate::ex::fail(crate::ex::Kind::ClassCast, &format!("{} is no {}", self.class().name, U::CLASS.name))
        }
        self.up::<U>().clone()
    }
    /// Is it of this class? Then it is kept there under its own name.
    pub fn bind<U: Obj>(&self, to: &mut Ref<U>) -> bool {
        let yes = self.a::<U>();
        if yes {
            *to = self.up::<U>().clone();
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
            (p as *mut Head).write(Head { info, count: AtomicU32::new(1) });
            let v = p.add(info.at) as *mut T;
            v.write(T::default());
            Ref(v)
        }
    }
}
impl<T> Clone for Ref<T> {
    #[inline]
    fn clone(&self) -> Self {
        if !self.0.is_null() {
            self.head().count.fetch_add(1, Relaxed);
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
#[cold]
#[inline(never)]
unsafe fn free(v: *mut u8) {
    unsafe {
        let p = v.sub(16);
        let info = (*(p as *const Head)).info;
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
        if self.is_null() || o.is_null() || self.class().id != o.class().id {
            return false;
        }
        unsafe { (self.head().info.same)(self.0 as *const u8, o.0 as *const u8) }.unwrap_or(false)
    }
    pub fn hash_code(&self) -> i32 {
        if self.is_null() {
            return 0;
        }
        unsafe { (self.head().info.hash)(self.0 as *const u8) }.unwrap_or(((self.0 as usize) >> 4) as i32)
    }
    pub fn to_str(&self) -> Str {
        if self.is_null() {
            return Str::lit("null");
        }
        unsafe { (self.head().info.say)(self.0 as *const u8) }.unwrap_or_else(|| Str::from(format!("{}@{:x}", self.class().name, self.0 as usize)))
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
impl<T> Var<T> {
    pub const fn new(v: T) -> Self {
        Var(UnsafeCell::new(v))
    }
    #[inline]
    pub fn set(&self, v: T) {
        // the old value goes away last: what it holds may look here
        let old = unsafe { std::ptr::replace(self.0.get(), v) };
        drop(old);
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
    #[inline]
    pub fn init(&self, v: T) {
        unsafe { *self.0.get() = v }
    }
}
impl<T> Deref for Fin<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        unsafe { &*self.0.get() }
    }
}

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
change_vol!(add Add +, sub Sub -, or BitOr |);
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
