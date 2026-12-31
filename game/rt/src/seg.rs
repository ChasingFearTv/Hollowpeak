//! Memory by address: what the simulation and the renderer are handed.
use crate::shared::{Ref, Var};
use crate::{Arr, Buf, Str};
use std::marker::PhantomData;

/// What lies in memory.
pub struct Layout<T>(PhantomData<T>);
impl<T> Clone for Layout<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Layout<T> {}
pub const BYTE: Layout<i8> = Layout(PhantomData);
pub const SHORT: Layout<i16> = Layout(PhantomData);
pub const INT: Layout<i32> = Layout(PhantomData);
pub const LONG: Layout<i64> = Layout(PhantomData);
pub const FLOAT: Layout<f32> = Layout(PhantomData);
pub const DOUBLE: Layout<f64> = Layout(PhantomData);

/// A piece of memory, and what keeps it there.
#[derive(Default)]
pub struct Seg {
    at: usize,
    size: i64,
    keep: Option<(usize, fn(usize), fn(usize))>,
}
impl Clone for Seg {
    fn clone(&self) -> Self {
        if let Some((a, hold, _)) = self.keep {
            hold(a)
        }
        Seg { at: self.at, size: self.size, keep: self.keep }
    }
}
impl Drop for Seg {
    fn drop(&mut self) {
        if let Some((a, _, off)) = self.keep {
            off(a)
        }
    }
}
impl PartialEq for Seg {
    fn eq(&self, o: &Self) -> bool {
        self.at == o.at && self.size == o.size
    }
}
impl Seg {
    pub const NULL: Seg = Seg { at: 0, size: 0, keep: None };
    /// Nothing at all. Address 0 is something: see `address`.
    pub fn is_null(&self) -> bool {
        self.at == 0
    }
    pub fn at(at: usize) -> Seg {
        Seg { at, size: i64::MAX, keep: None }
    }
    /// The values of an array where they lie. Nothing for no array.
    pub fn of<T: 'static>(a: &Arr<T>) -> Seg {
        if a.is_null() {
            return Seg::NULL;
        }
        Arr::<T>::hold(a.ref_id());
        Seg { at: a.as_ptr() as usize, size: a.len() as i64 * size_of::<T>() as i64, keep: Some((a.ref_id(), Arr::<T>::hold, Arr::<T>::let_go)) }
    }
    pub fn of_buf(b: &impl Rest) -> Seg {
        let (at, size) = b.rest();
        Seg { at, size, keep: None }
    }
    /// New memory full of zeros.
    pub fn room(bytes: i64) -> Seg {
        let a = Arr::<[u64; 2]>::make(((bytes + 15) / 16) as i32, |_| [0; 2]);
        let s = Seg::of(&a);
        Seg { at: s.at, size: bytes, keep: s.keep.inspect(|k| k.1(k.0)) }
    }
    pub fn room_of<T>(_: Layout<T>, n: i64) -> Seg {
        Seg::room(n * size_of::<T>() as i64)
    }
    pub fn copy_of<T: Clone + 'static>(a: &Arr<T>) -> Seg {
        Seg::of(&a.copy())
    }
    /// A text with a 0 at its end.
    pub fn of_text(s: &Str) -> Seg {
        let b = s.as_str().as_bytes();
        Seg::of(&Arr::make(b.len() as i32 + 1, |i| b.get(i as usize).copied().unwrap_or(0) as i8))
    }
    #[inline]
    pub fn ptr(&self) -> *mut u8 {
        self.at as *mut u8
    }
    pub fn address(&self) -> i64 {
        self.at as i64
    }
    pub fn byte_size(&self) -> i64 {
        self.size
    }
    /// The same memory with another size.
    pub fn sized(&self, n: i64) -> Seg {
        let mut s = self.clone();
        s.size = n;
        s
    }
    pub fn after(&self, by: i64) -> Seg {
        let mut s = self.clone();
        s.at += by as usize;
        s.size -= by;
        s
    }
    pub fn part(&self, by: i64, n: i64) -> Seg {
        self.after(by).sized(n)
    }
    #[inline]
    fn place<T>(&self, at: i64) -> *mut T {
        if at < 0 || at + size_of::<T>() as i64 > self.size {
            crate::fail(crate::ExKind::Index, &format!("byte {at} of {}", self.size))
        }
        (self.at as i64 + at) as *mut T
    }
    #[inline]
    pub fn get<T: Copy>(&self, _: Layout<T>, at: i64) -> T {
        unsafe { self.place::<T>(at).read_unaligned() }
    }
    #[inline]
    pub fn set<T: Copy>(&self, _: Layout<T>, at: i64, v: T) {
        unsafe { self.place::<T>(at).write_unaligned(v) }
    }
    pub fn get_nth<T: Copy>(&self, l: Layout<T>, i: i64) -> T {
        self.get(l, i * size_of::<T>() as i64)
    }
    pub fn set_nth<T: Copy>(&self, l: Layout<T>, i: i64, v: T) {
        self.set(l, i * size_of::<T>() as i64, v)
    }
    /// Values from here into an array.
    pub fn copy_out<T: Copy>(s: &Seg, l: Layout<T>, at: i64, to: &Arr<T>, from: i32, n: i32) {
        for i in 0..n {
            to.set(from + i, s.get(l, at + i as i64 * size_of::<T>() as i64))
        }
    }
    /// Values of an array to here.
    pub fn copy_in<T: Copy>(a: &Arr<T>, from: i32, s: &Seg, l: Layout<T>, at: i64, n: i32) {
        for i in 0..n {
            s.set(l, at + i as i64 * size_of::<T>() as i64, a[from + i])
        }
    }
    pub fn to_arr<T: Copy>(&self, l: Layout<T>) -> Arr<T> {
        Arr::make((self.size / size_of::<T>() as i64) as i32, |i| self.get_nth(l, i as i64))
    }
    pub fn fill(&self, v: i8) {
        unsafe { std::ptr::write_bytes(self.at as *mut u8, v as u8, self.size as usize) }
    }
    /// The text here, up to its 0.
    pub fn text(&self) -> Str {
        if self.at == 0 {
            return Str::NULL;
        }
        Str::from(unsafe { std::ffi::CStr::from_ptr(self.at as *const _) }.to_string_lossy().into_owned())
    }
    pub fn as_buf(&self) -> Buf {
        Buf::at(self.at, self.size as i32)
    }
}

/// Whole numbers or floats in a row, written and read from front to back.
pub struct View<T> {
    b: Buf,
    p: Ref<Place>,
    /// The first byte is the highest one.
    big: bool,
    _t: PhantomData<T>,
}
#[derive(Default)]
struct Place {
    pos: Var<i32>,
    lim: Var<i32>,
}
impl crate::Obj for Place {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 21, name: "java.nio.IntBuffer", above: &[] };
}
impl<T> Clone for View<T> {
    fn clone(&self) -> Self {
        View { b: self.b.clone(), p: self.p.clone(), big: self.big, _t: PhantomData }
    }
}
impl<T> Default for View<T> {
    fn default() -> Self {
        View { b: Buf::default(), p: Ref::NULL, big: false, _t: PhantomData }
    }
}
impl<T> PartialEq for View<T> {
    fn eq(&self, o: &Self) -> bool {
        self.p == o.p
    }
}
unsafe impl<T> Send for View<T> {}
unsafe impl<T> Sync for View<T> {}
pub type Ints = View<i32>;
pub type Floats = View<f32>;
pub type Shorts = View<i16>;
/// Where the rest of some bytes lies and how much it is.
pub trait Rest {
    fn rest(&self) -> (usize, i64);
}
impl Rest for Buf {
    fn rest(&self) -> (usize, i64) {
        (self.here() as usize, self.remaining() as i64)
    }
}
impl<T: Copy + 'static> Rest for View<T> {
    fn rest(&self) -> (usize, i64) {
        let n = self.p.lim.get() - self.p.pos.get();
        (self.at_(self.p.pos.get(), 0) as usize, n as i64 * size_of::<T>() as i64)
    }
}
impl<T: Copy + 'static> View<T> {
    pub fn is_null(&self) -> bool {
        self.p.is_null()
    }
    pub fn new(n: i32) -> Self {
        Self::of(&Buf::new(n * size_of::<T>() as i32))
    }
    /// What is left of these bytes.
    pub fn of(b: &Buf) -> Self {
        let big = b.is_big();
        let b = b.slice();
        let p = Ref::<Place>::alloc();
        p.lim.set(b.capacity() / size_of::<T>() as i32);
        View { b, p, big, _t: PhantomData }
    }
    #[inline]
    fn at_(&self, i: i32, n: i32) -> *mut T {
        if i < 0 || n < 0 || i + n > self.p.lim.get() {
            crate::fail(crate::ExKind::Index, &format!("{i} to {} of {}", i + n, self.p.lim.get()))
        }
        unsafe { (self.b.address() as *mut T).add(i as usize) }
    }
    pub fn address(&self) -> *mut T {
        self.b.address() as *mut T
    }
    /// Turns the bytes of each number around where they lie the other way than here.
    fn turn(&self, p: *mut T, n: usize) {
        if self.big {
            let w = size_of::<T>();
            unsafe { std::slice::from_raw_parts_mut(p as *mut u8, n * w) }.chunks_exact_mut(w).for_each(|c| c.reverse())
        }
    }
    pub fn at(&self, i: i32) -> T {
        let mut v = unsafe { self.at_(i, 1).read_unaligned() };
        self.turn(&mut v, 1);
        v
    }
    pub fn put_at(&self, i: i32, v: T) {
        let p = self.at_(i, 1);
        unsafe { p.write_unaligned(v) }
        self.turn(p, 1)
    }
    pub fn put(&self, v: T) -> &Self {
        self.put_at(self.p.pos.get(), v);
        self.p.pos.add(1);
        self
    }
    pub fn read(&self, a: &Arr<T>) -> Self {
        unsafe { std::ptr::copy_nonoverlapping(self.at_(self.p.pos.get(), a.len()) as *const u8, a.as_ptr() as *mut u8, size_of_val(a.slice())) }
        self.turn(a.as_ptr() as *mut T, a.len() as usize);
        self.p.pos.add(a.len());
        self.clone()
    }
    pub fn write(&self, a: &Arr<T>) -> &Self {
        self.write_at(self.p.pos.get(), a);
        self.p.pos.add(a.len());
        self
    }
    /// n of the numbers of a, beginning with number from.
    pub fn write_part(&self, a: &Arr<T>, from: i32, n: i32) -> &Self {
        let (i, s) = (self.p.pos.get(), &a.slice()[from as usize..(from + n) as usize]);
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr() as *const u8, self.at_(i, n) as *mut u8, size_of_val(s)) }
        self.turn(self.at_(i, n), n as usize);
        self.p.pos.add(n);
        self
    }
    pub fn write_at(&self, i: i32, a: &Arr<T>) -> &Self {
        unsafe { std::ptr::copy_nonoverlapping(a.as_ptr() as *const u8, self.at_(i, a.len()) as *mut u8, size_of_val(a.slice())) }
        self.turn(self.at_(i, a.len()), a.len() as usize);
        self
    }
    pub fn write_from(&self, i: i32, o: &Self, from: i32, n: i32) -> Self {
        unsafe { std::ptr::copy(o.at_(from, n) as *const u8, self.at_(i, n) as *mut u8, n as usize * size_of::<T>()) }
        if self.big != o.big { View { big: true, ..self.clone() }.turn(self.at_(i, n), n as usize) }
        self.clone()
    }
    pub fn clear(&self) -> Self {
        self.p.pos.set(0);
        self.p.lim.set(self.capacity());
        self.clone()
    }
    pub fn flip(&self) -> Self {
        self.p.lim.set(self.p.pos.get());
        self.p.pos.set(0);
        self.clone()
    }
    pub fn remaining(&self) -> i32 {
        self.p.lim.get() - self.p.pos.get()
    }
    pub fn limit(&self) -> i32 {
        self.p.lim.get()
    }
    pub fn capacity(&self) -> i32 {
        self.b.capacity() / size_of::<T>() as i32
    }
}

/// CRC-32C, with which packed files are checked.
#[derive(Default)]
pub struct Crc(Var<u32>);
impl Crc {
    pub fn new() -> Crc {
        Crc(Var::new(!0))
    }
    fn go(&self, b: &[u8]) {
        static T: std::sync::LazyLock<[u32; 256]> = std::sync::LazyLock::new(|| std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 != 0 { c >> 1 ^ 0x82f63b78 } else { c >> 1 })));
        let t = &*T;
        self.0.set(b.iter().fold(self.0.get(), |c, b| t[((c ^ *b as u32) & 255) as usize] ^ c >> 8))
    }
    pub fn update(&self, b: &Arr<i8>) {
        self.go(crate::streams::raw(b))
    }
    pub fn update_one(&self, b: i32) {
        self.go(&[b as u8])
    }
    pub fn update_part(&self, b: &Arr<i8>, from: i32, n: i32) {
        self.go(&crate::streams::raw(b)[from as usize..(from + n) as usize])
    }
    pub fn get_value(&self) -> i64 {
        !self.0.get() as i64
    }
}
