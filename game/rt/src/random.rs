//! Chance. The same seed has to give the same numbers as ever: people, houses and prizes are drawn from it.
use crate::shared::{Ref, Var};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const MUL: i64 = 0x5DEECE66D;
const MASK: i64 = (1 << 48) - 1;

#[derive(Default)]
pub struct State {
    seed: Var<i64>,
    next: Var<Option<f64>>,
    /// Where the numbers lie instead when somebody else draws from them too: the seed, the next normal number and whether there is one.
    at: Var<[usize; 3]>,
}
impl crate::Obj for State {
    const CLASS: crate::Class = crate::Class { id: u32::MAX, name: "java.util.Random", above: &[] };
}
#[derive(Clone, Default, PartialEq)]
pub struct Random(Ref<State>);
impl Random {
    pub const NULL: Random = Random(Ref::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    pub fn new(seed: i64) -> Random {
        let r = Random(Ref::alloc());
        r.set_seed(seed);
        r
    }
    /// This thread's own.
    pub fn ours() -> Random {
        thread_local!(static OURS: Random = Random::fresh());
        OURS.with(|r| r.clone())
    }
    /// Another one each time.
    pub fn fresh() -> Random {
        static N: AtomicU64 = AtomicU64::new(8682522807148012);
        let n = N.try_update(Relaxed, Relaxed, |v| Some(v.wrapping_mul(1181783497276652981))).unwrap();
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
        Random::new((n ^ t) as i64)
    }
    /// Draws from numbers in a creature's record, which others use as well.
    pub fn shared(seed: usize, next: usize, has: usize) -> Random {
        let r = Random(Ref::alloc());
        r.0.at.set([seed, next, has]);
        r
    }
    fn seed(&self) -> i64 {
        let a = self.0.at.get();
        if a[0] != 0 { unsafe { *(a[0] as *const i64) } } else { self.0.seed.get() }
    }
    fn keep(&self, s: i64) {
        let a = self.0.at.get();
        if a[0] != 0 { unsafe { *(a[0] as *mut i64) = s } } else { self.0.seed.set(s) }
    }
    pub fn set_seed(&self, s: i64) {
        self.keep((s ^ MUL) & MASK);
        let a = self.0.at.get();
        if a[2] != 0 { unsafe { *(a[2] as *mut i64) = 0 } } else { self.0.next.set(None) }
    }
    #[inline]
    fn bits(&self, n: u32) -> i32 {
        let s = self.seed().wrapping_mul(MUL).wrapping_add(0xB) & MASK;
        self.keep(s);
        (s >> (48 - n)) as i32
    }
    pub fn next_int(&self) -> i32 {
        self.bits(32)
    }
    pub fn next_int_below(&self, n: i32) -> i32 {
        if n <= 0 {
            crate::fail(crate::ExKind::IllegalArgument, "bound must be positive")
        }
        let mut r = self.bits(31);
        let m = n - 1;
        if n & m == 0 {
            return ((n as i64 * r as i64) >> 31) as i32;
        }
        loop {
            let u = r;
            r = u % n;
            if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                return r;
            }
            r = self.bits(31);
        }
    }
    pub fn next_long(&self) -> i64 {
        let h = (self.bits(32) as i64) << 32;
        h.wrapping_add(self.bits(32) as i64)
    }
    pub fn next_boolean(&self) -> bool {
        self.bits(1) != 0
    }
    pub fn next_float(&self) -> f32 {
        self.bits(24) as f32 * (1. / (1 << 24) as f32)
    }
    pub fn next_double(&self) -> f64 {
        let h = (self.bits(26) as i64) << 27;
        (h + self.bits(27) as i64) as f64 * (1. / (1u64 << 53) as f64)
    }
    pub fn next_gaussian(&self) -> f64 {
        let a = self.0.at.get();
        if a[2] != 0 {
            unsafe {
                if *(a[2] as *const i64) != 0 {
                    *(a[2] as *mut i64) = 0;
                    return *(a[1] as *const f64);
                }
            }
        } else if let Some(v) = self.0.next.get() {
            self.0.next.set(None);
            return v;
        }
        loop {
            let (u, v) = (2. * self.next_double() - 1., 2. * self.next_double() - 1.);
            let s = u * u + v * v;
            if s < 1. && s != 0. {
                let m = (-2. * hpcore::exact::ln(s) / s).sqrt();
                if a[2] != 0 {
                    unsafe {
                        *(a[1] as *mut f64) = v * m;
                        *(a[2] as *mut i64) = 1;
                    }
                } else {
                    self.0.next.set(Some(v * m))
                }
                return u * m;
            }
        }
    }
}
