//! What can be looked up in a table or put in order: hashes and order are the ones the game has always had, because lists that come out of a table
//! in another order would change what is drawn from them by chance.
use crate::shared::Ref;
use crate::{Arr, Str};

pub trait Key: Clone {
    fn hash(&self) -> i32;
    fn same(&self, o: &Self) -> bool;
    /// Below, at or above 0.
    fn order(&self, _o: &Self) -> i32 {
        crate::fail(crate::ExKind::ClassCast, "no order")
    }
}
macro_rules! whole {
    ($($t:ty),*) => { $(impl Key for $t {
        #[inline] fn hash(&self) -> i32 { *self as i32 }
        #[inline] fn same(&self, o: &Self) -> bool { self == o }
        #[inline] fn order(&self, o: &Self) -> i32 { self.cmp(o) as i32 }
    })* };
}
whole!(i8, i16, u16, i32);
impl Key for i64 {
    #[inline]
    fn hash(&self) -> i32 {
        (*self ^ ((*self as u64) >> 32) as i64) as i32
    }
    #[inline]
    fn same(&self, o: &Self) -> bool {
        self == o
    }
    #[inline]
    fn order(&self, o: &Self) -> i32 {
        self.cmp(o) as i32
    }
}
impl Key for bool {
    fn hash(&self) -> i32 {
        if *self { 1231 } else { 1237 }
    }
    fn same(&self, o: &Self) -> bool {
        self == o
    }
    fn order(&self, o: &Self) -> i32 {
        self.cmp(o) as i32
    }
}
impl Key for f64 {
    fn hash(&self) -> i32 {
        let b = if self.is_nan() { 0x7ff8000000000000u64 as i64 } else { self.to_bits() as i64 };
        b.hash()
    }
    fn same(&self, o: &Self) -> bool {
        self.is_nan() && o.is_nan() || self.to_bits() == o.to_bits()
    }
    fn order(&self, o: &Self) -> i32 {
        crate::num::compare(*self, *o)
    }
}
impl Key for f32 {
    fn hash(&self) -> i32 {
        if self.is_nan() { 0x7fc00000 } else { self.to_bits() as i32 }
    }
    fn same(&self, o: &Self) -> bool {
        self.is_nan() && o.is_nan() || self.to_bits() == o.to_bits()
    }
    fn order(&self, o: &Self) -> i32 {
        crate::num::compare(*self as f64, *o as f64)
    }
}
impl Key for Str {
    fn hash(&self) -> i32 {
        self.hash_code()
    }
    fn same(&self, o: &Self) -> bool {
        self.equals(o)
    }
    fn order(&self, o: &Self) -> i32 {
        self.compare_to(o)
    }
}
impl<T> Key for Ref<T> {
    fn hash(&self) -> i32 {
        self.hash_code()
    }
    fn same(&self, o: &Self) -> bool {
        self.equals(o)
    }
}
/// Arrays are only equal to themselves.
impl<T> Key for Arr<T> {
    fn hash(&self) -> i32 {
        (self.ref_id() >> 4) as i32
    }
    fn same(&self, o: &Self) -> bool {
        self == o
    }
}
/// Adds one more value to the hash of a record.
pub fn mix(h: i32, v: i32) -> i32 {
    h.wrapping_mul(31).wrapping_add(v)
}
/// Objects.hash
#[macro_export]
macro_rules! hash_all {
    ($($v:expr),* $(,)?) => {{ let h = 1; $( let h = $crate::key::mix(h, $crate::Key::hash(&$v)); )* h }};
}
macro_rules! by_pointer { ($([$($g:tt)*] $t:ty),* $(,)?) => { $(impl<$($g)*> Key for $t {
    fn hash(&self) -> i32 { 0 }
    fn same(&self, o: &Self) -> bool { self == o }
})* }; }
by_pointer!([K, V] crate::Map<K, V>, [T] crate::Set<T>, [T] crate::Deque<T>, [T: ?Sized] crate::Fun<T>, [T] crate::Task<T>, [] crate::Random, [T] crate::Weak<T>, [] crate::Ex);
impl<T: Key> Key for Option<T> {
    fn hash(&self) -> i32 {
        self.as_ref().map_or(0, |v| v.hash())
    }
    fn same(&self, o: &Self) -> bool {
        match (self, o) {
            (None, None) => true,
            (Some(a), Some(b)) => a.same(b),
            _ => false,
        }
    }
}
