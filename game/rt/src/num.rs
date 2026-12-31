//! Numbers. Rounding, remainders and the way "not a number" passes through are part of how the game plays, so they stay as they were.
use hpcore as _;

pub trait One {
    const ONE: Self;
}
macro_rules! one { ($($t:ty = $v:expr),*) => { $(impl One for $t { const ONE: $t = $v; })* }; }
one!(i8 = 1, i16 = 1, u16 = 1, i32 = 1, i64 = 1, f32 = 1., f64 = 1.);

pub trait Num: Copy + PartialOrd {
    fn most(a: Self, b: Self) -> Self;
    fn least(a: Self, b: Self) -> Self;
}
macro_rules! whole { ($($t:ty),*) => { $(impl Num for $t {
    #[inline] fn most(a: $t, b: $t) -> $t { if a >= b { a } else { b } }
    #[inline] fn least(a: $t, b: $t) -> $t { if a <= b { a } else { b } }
})* }; }
whole!(i32, i64);
macro_rules! broken { ($($t:ty),*) => { $(impl Num for $t {
    #[inline] fn most(a: $t, b: $t) -> $t { if a != a { a } else if a == 0. && b == 0. { if a.is_sign_negative() { b } else { a } } else if a >= b { a } else { b } }
    #[inline] fn least(a: $t, b: $t) -> $t { if a != a { a } else if a == 0. && b == 0. { if a.is_sign_negative() { a } else { b } } else if a <= b { a } else { b } }
})* }; }
broken!(f32, f64);
/// The larger one; not a number when one of them is none.
#[inline]
pub fn max<T: Num>(a: T, b: T) -> T {
    T::most(a, b)
}
#[inline]
pub fn min<T: Num>(a: T, b: T) -> T {
    T::least(a, b)
}
#[inline]
pub fn clamp(v: f64, a: f64, b: f64) -> f64 {
    min(b, max(v, a))
}
#[inline]
pub fn clamp_f(v: f32, a: f32, b: f32) -> f32 {
    min(b, max(v, a))
}
#[inline]
pub fn clamp_i(v: i64, a: i32, b: i32) -> i32 {
    v.max(a as i64).min(b as i64) as i32
}
/// The nearest whole number, halves upwards.
#[inline]
pub fn round(v: f64) -> i64 {
    let f = v.floor();
    if v - f >= 0.5 { f as i64 + 1 } else { f as i64 }
}
#[inline]
pub fn round_f(v: f32) -> i32 {
    let f = v.floor();
    if v - f >= 0.5 { f as i32 + 1 } else { f as i32 }
}
#[inline]
pub fn rint(v: f64) -> f64 {
    v.round_ties_even()
}
pub trait Sign: Copy {
    fn sign(self) -> Self;
}
macro_rules! sign { ($($t:ty),*) => { $(impl Sign for $t { #[inline] fn sign(self) -> $t { if self > 0. { 1. } else if self < 0. { -1. } else { self } } })* }; }
sign!(f32, f64);
/// -1, 0 or 1; 0 and not a number stay what they are.
#[inline]
pub fn signum<T: Sign>(v: T) -> T {
    v.sign()
}
#[inline]
pub fn floor_mod(a: i32, b: i32) -> i32 {
    let m = a % b;
    if m != 0 && (m ^ b) < 0 { m + b } else { m }
}
#[inline]
pub fn floor_mod_l(a: i64, b: i64) -> i64 {
    let m = a % b;
    if m != 0 && (m ^ b) < 0 { m + b } else { m }
}
#[inline]
pub fn floor_div(a: i32, b: i32) -> i32 {
    let q = a / b;
    if (a ^ b) < 0 && q * b != a { q - 1 } else { q }
}
pub fn compare(a: f64, b: f64) -> i32 {
    if a < b {
        return -1;
    }
    if a > b {
        return 1;
    }
    let bits = |v: f64| if v.is_nan() { 0x7ff8000000000000 } else { v.to_bits() as i64 };
    bits(a).cmp(&bits(b)) as i32
}
pub fn compare_f(a: f32, b: f32) -> i32 {
    compare(a as f64, b as f64)
}
#[inline]
pub fn compare_i(a: i32, b: i32) -> i32 {
    a.cmp(&b) as i32
}
#[inline]
pub fn compare_l(a: i64, b: i64) -> i32 {
    a.cmp(&b) as i32
}
/// The remainder that lies nearest to 0.
pub fn ieee_remainder(a: f64, b: f64) -> f64 {
    if b == 0. || !a.is_finite() || b.is_nan() {
        return f64::NAN;
    }
    if b.is_infinite() {
        return a;
    }
    let (x, b) = (a.abs() % (2. * b.abs()), b.abs());
    let r = if x * 2. > b { let r = x - b; if r * 2. >= b { r - b } else { r } } else { x };
    if a.is_sign_negative() { -r } else { r }
}
/// The length of (x, y), to the last bit what it was.
#[inline]
pub fn hypot(x: f64, y: f64) -> f64 {
    let (a, b) = (x.abs(), y.abs());
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    if hi < 1e150 && (lo > 1e-150 || lo == 0.) { hpcore::exact::hypot(x, y) } else { x.hypot(y) }
}
pub fn bit_count(v: i32) -> i32 {
    v.count_ones() as i32
}
pub fn highest_one_bit(v: i32) -> i32 {
    if v == 0 { 0 } else { (0x80000000u32 >> v.leading_zeros()) as i32 }
}
pub fn trailing_zeros(v: i32) -> i32 {
    v.trailing_zeros() as i32
}
/// Math.random
pub fn chance() -> f64 {
    thread_local!(static R: crate::Random = crate::Random::fresh());
    R.with(|r| r.next_double())
}
#[inline]
pub fn floor_div_l(a: i64, b: i64) -> i64 {
    let q = a / b;
    if a % b != 0 && (a < 0) != (b < 0) { q - 1 } else { q }
}
/// i++ of a local, where its old value is used
#[inline]
pub fn inc<T: Copy + std::ops::Add<Output = T> + One>(v: &mut T) -> T {
    let o = *v;
    *v = o + T::ONE;
    o
}
#[inline]
pub fn dec<T: Copy + std::ops::Sub<Output = T> + One>(v: &mut T) -> T {
    let o = *v;
    *v = o - T::ONE;
    o
}
