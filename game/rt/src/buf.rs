//! Room for bytes that is written and read from front to back: what goes to the graphics card and into packed files.
use crate::shared::{Ref, Var};
use crate::{Arr, ExKind, fail};

#[derive(Default)]
pub struct BufIn {
    v: Var<Vec<u64>>,
    /// Memory that belongs to somebody else, for example to the graphics card.
    at: Var<usize>,
    big: Var<bool>,
}
impl Drop for BufIn {
    fn drop(&mut self) {
        crate::heap::BUFFERS.fetch_sub(self.v.peek().len() * 8, std::sync::atomic::Ordering::Relaxed);
    }
}
impl crate::Obj for BufIn {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 6, name: "java.nio.ByteBuffer", above: &[] };
}
#[derive(Default)]
pub struct Mark {
    pos: Var<i32>,
    lim: Var<i32>,
    cap: Var<i32>,
    from: Var<i32>,
}
impl crate::Obj for Mark {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 7, name: "java.nio.Buffer", above: &[] };
}
#[derive(Clone, Default, PartialEq)]
pub struct Buf {
    m: Ref<BufIn>,
    p: Ref<Mark>,
}
macro_rules! typed {
    ($($get:ident $get_at:ident $put:ident $put_at:ident $t:ty),*) => { $(
        #[inline]
        pub fn $get(&self) -> $t { let v = self.$get_at(self.p.pos.get()); self.p.pos.add(size_of::<$t>() as i32); v }
        #[inline]
        pub fn $get_at(&self, i: i32) -> $t { let p = self.room(i, size_of::<$t>()); let b = unsafe { *(p as *const [u8; size_of::<$t>()]) }; if self.m.big.get() { <$t>::from_be_bytes(b) } else { <$t>::from_le_bytes(b) } }
        #[inline]
        pub fn $put(&self, v: $t) -> Buf { self.$put_at(self.p.pos.get(), v); self.p.pos.add(size_of::<$t>() as i32); self.clone() }
        #[inline]
        pub fn $put_at(&self, i: i32, v: $t) -> &Buf { let p = self.room(i, size_of::<$t>()); let b = if self.m.big.get() { v.to_be_bytes() } else { v.to_le_bytes() }; unsafe { *(p as *mut [u8; size_of::<$t>()]) = b }; self }
    )* };
}
impl Buf {
    pub fn is_null(&self) -> bool {
        self.p.is_null()
    }
    fn over(m: Ref<BufIn>, from: i32, cap: i32) -> Buf {
        let p = Ref::<Mark>::alloc();
        p.from.set(from);
        p.cap.set(cap);
        p.lim.set(cap);
        Buf { m, p }
    }
    /// Zeros, written with the low byte first: all of the game's own data is.
    pub fn new(n: i32) -> Buf {
        let m = Ref::<BufIn>::alloc();
        m.v.set(vec![0; (n as usize).div_ceil(8)]);
        crate::heap::BUFFERS.fetch_add(m.v.peek().len() * 8, std::sync::atomic::Ordering::Relaxed);
        m.at.set(m.v.peek().as_ptr() as usize);
        Buf::over(m, 0, n)
    }
    /// Whether the first byte of a number is the highest one.
    pub fn is_big(&self) -> bool {
        self.m.big.get()
    }
    /// The same with the high byte first, as Java begins.
    pub fn new_big(n: i32) -> Buf {
        let b = Buf::new(n);
        b.m.big.set(true);
        b
    }
    pub fn at(address: usize, n: i32) -> Buf {
        let m = Ref::<BufIn>::alloc();
        m.at.set(address);
        Buf::over(m, 0, n)
    }
    /// A copy of these bytes.
    pub fn of(b: &Arr<i8>) -> Buf {
        let o = Buf::new_big(b.len());
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr() as *const u8, o.address(), b.len() as usize) }
        o
    }
    pub fn of_bytes(b: &[u8]) -> Buf {
        let o = Buf::new(b.len() as i32);
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), o.address(), b.len()) }
        o
    }
    pub fn little(&self) -> Buf {
        self.m.big.set(false);
        self.clone()
    }
    #[inline]
    fn room(&self, i: i32, n: usize) -> *mut u8 {
        let p = &*self.p;
        if i < 0 || i as usize + n > p.lim.get() as usize {
            fail(ExKind::Index, &format!("byte {i} to {} of {}", i as usize + n, p.lim.get()))
        }
        (self.m.at.get() + p.from.get() as usize + i as usize) as *mut u8
    }
    /// Where its first byte lies.
    pub fn address(&self) -> *mut u8 {
        (self.m.at.get() + self.p.from.get() as usize) as *mut u8
    }
    /// Where the next byte lies.
    pub fn here(&self) -> *mut u8 {
        (self.address() as usize + self.p.pos.get() as usize) as *mut u8
    }
    pub fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.here(), self.remaining() as usize) }
    }
    typed!(get get_at put put_at i8, get_short get_short_at put_short put_short_at i16, get_int get_int_at put_int put_int_at i32, get_long get_long_at put_long put_long_at i64, get_float get_float_at put_float put_float_at f32);
    pub fn put_bytes(&self, b: &Arr<i8>) -> Buf {
        self.put_bytes_at(self.position(), b, 0, b.len());
        self.p.pos.add(b.len());
        self.clone()
    }
    pub fn put_bytes_at(&self, i: i32, b: &Arr<i8>, from: i32, n: i32) {
        let p = self.room(i, n as usize);
        let s = &b.slice()[from as usize..(from + n) as usize];
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr() as *const u8, p, s.len()) }
    }
    pub fn get_bytes(&self, b: &Arr<i8>) -> Buf {
        self.get_bytes_at(self.position(), b);
        self.p.pos.add(b.len());
        self.clone()
    }
    pub fn get_bytes_at(&self, i: i32, b: &Arr<i8>) {
        let p = self.room(i, b.len() as usize);
        unsafe { std::ptr::copy_nonoverlapping(p, b.as_ptr() as *mut u8, b.len() as usize) }
    }
    /// asIntBuffer().put(a), asFloatBuffer().get(a) and so on: whole arrays from here on, without moving.
    pub fn write_ints(&self, i: i32, a: &Arr<i32>) {
        for (k, v) in a.slice().iter().enumerate() {
            self.put_int_at(i + k as i32 * 4, *v);
        }
    }
    pub fn write_floats(&self, i: i32, a: &Arr<f32>) {
        for (k, v) in a.slice().iter().enumerate() {
            self.put_float_at(i + k as i32 * 4, *v);
        }
    }
    pub fn read_ints(&self, a: &Arr<i32>) {
        for k in 0..a.len() {
            a.set(k, self.get_int_at(self.position() + k * 4))
        }
    }
    pub fn read_floats(&self, a: &Arr<f32>) {
        for k in 0..a.len() {
            a.set(k, self.get_float_at(self.position() + k * 4))
        }
    }
    pub fn position(&self) -> i32 {
        self.p.pos.get()
    }
    pub fn set_position(&self, i: i32) -> Buf {
        if i < 0 || i > self.p.lim.get() {
            fail(ExKind::IllegalArgument, &format!("position {i} of {}", self.p.lim.get()))
        }
        self.p.pos.set(i);
        self.clone()
    }
    pub fn limit(&self) -> i32 {
        self.p.lim.get()
    }
    pub fn set_limit(&self, i: i32) -> Buf {
        self.p.lim.set(i);
        self.p.pos.set(self.p.pos.get().min(i));
        self.clone()
    }
    pub fn capacity(&self) -> i32 {
        self.p.cap.get()
    }
    pub fn remaining(&self) -> i32 {
        self.p.lim.get() - self.p.pos.get()
    }
    pub fn clear(&self) -> Buf {
        self.p.pos.set(0);
        self.p.lim.set(self.p.cap.get());
        self.clone()
    }
    pub fn flip(&self) -> Buf {
        self.p.lim.set(self.p.pos.get());
        self.p.pos.set(0);
        self.clone()
    }
    pub fn duplicate(&self) -> Buf {
        let b = Buf::over(self.m.clone(), self.p.from.get(), self.p.cap.get());
        b.p.pos.set(self.p.pos.get());
        b.p.lim.set(self.p.lim.get());
        b
    }
    pub fn slice(&self) -> Buf {
        self.slice_at(self.position(), self.remaining())
    }
    pub fn slice_at(&self, i: i32, n: i32) -> Buf {
        self.room(i, n as usize);
        Buf::over(self.m.clone(), self.p.from.get() + i, n)
    }
    /// All its bytes as an array of their own.
    pub fn array(&self) -> Arr<i8> {
        let n = self.capacity();
        let a = Arr::new(n);
        unsafe { std::ptr::copy_nonoverlapping(self.address(), a.as_ptr() as *mut u8, n as usize) }
        a
    }
}
