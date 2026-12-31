//! A value of any kind: what lists of mixed things and files of settings hold.
use crate::list::Null;
use crate::shared::{Blank, Obj, Ref, Weakly};
use crate::text::{Part, Parted, Say};
use crate::{Arr, ExKind, Key, List, Map, Set, Str, fail};
use std::any::TypeId;
use std::sync::Arc;

/// What does not lie in a place of its own.
pub trait Odd {
    fn any(&self) -> &dyn std::any::Any;
    fn equal(&self, o: &dyn Odd) -> bool;
    fn code(&self) -> i32;
    fn text(&self, to: &mut String);
}
#[derive(Clone, Default)]
enum In {
    #[default]
    None,
    Obj(Ref<Blank>),
    Int(i32),
    Num(f64),
    Bool(bool),
    Text(Str),
    Kind(i16, TypeId, &'static [&'static str]),
    Odd(Arc<dyn Odd>),
}
/// A value of any kind, or nothing.
#[derive(Clone, Default)]
pub struct Any(In);
unsafe impl Send for Any {}
unsafe impl Sync for Any {}
/// Everything that can be such a value.
pub trait Thing: Sized {
    fn wrap(self) -> Any;
    fn unwrap(a: &Any) -> Option<Self>;
    /// What nothing becomes.
    fn absent() -> Self;
}
impl Any {
    pub const NULL: Any = Any(In::None);
    #[inline]
    pub fn of<T: Thing>(t: T) -> Any {
        t.wrap()
    }
    /// Something that is only equal to itself.
    pub fn fresh() -> Any {
        Any(In::Obj(Ref::alloc()))
    }
    pub fn kind(i: i16, t: TypeId, names: &'static [&'static str]) -> Any {
        Any(In::Kind(i, t, names))
    }
    pub fn as_kind(&self, t: TypeId) -> Option<i16> {
        match &self.0 {
            In::Kind(i, q, _) if *q == t => Some(*i),
            _ => None,
        }
    }
    #[inline]
    pub fn is_null(&self) -> bool {
        matches!(self.0, In::None)
    }
    /// It as what it is known to be.
    #[inline]
    pub fn take<T: Thing>(&self) -> T {
        if self.is_null() {
            return T::absent();
        }
        T::unwrap(self).unwrap_or_else(|| fail(ExKind::ClassCast, &format!("{} is no {}", self.to_str(), std::any::type_name::<T>())))
    }
    pub fn holds<T: Thing>(&self) -> bool {
        !self.is_null() && T::unwrap(self).is_some()
    }
    pub fn bind_to<T: Thing>(&self, to: &mut T) -> bool {
        if self.is_null() {
            return false;
        }
        match T::unwrap(self) {
            Some(t) => {
                *to = t;
                true
            }
            None => false,
        }
    }
    pub fn number(&self) -> f64 {
        match &self.0 {
            In::Int(i) => *i as f64,
            In::Num(d) => *d,
            In::None => crate::shared::null(),
            In::Odd(o) => {
                let a = o.any();
                a.downcast_ref::<f32>().map(|v| *v as f64).or_else(|| a.downcast_ref::<i64>().map(|v| *v as f64)).unwrap_or_else(|| fail(ExKind::ClassCast, "no number"))
            }
            _ => fail(ExKind::ClassCast, "no number"),
        }
    }
    pub fn equals(&self, o: &Any) -> bool {
        match (&self.0, &o.0) {
            (In::None, _) => crate::shared::null(),
            (In::Obj(a), In::Obj(b)) => a.equals(b),
            (In::Odd(a), In::Odd(b)) => a.equal(&**b),
            _ => self == o,
        }
    }
    pub fn hash_code(&self) -> i32 {
        match &self.0 {
            In::None => 0,
            In::Obj(a) => a.hash_code(),
            In::Int(i) => *i,
            In::Num(d) => Key::hash(d),
            In::Bool(b) => Key::hash(b),
            In::Text(s) => s.hash_code(),
            In::Kind(i, _, _) => *i as i32,
            In::Odd(o) => o.code(),
        }
    }
    pub fn to_str(&self) -> Str {
        crate::cat!(self)
    }
    /// The object in it, or nothing.
    pub fn object(&self) -> Ref<crate::shared::Blank> {
        match &self.0 {
            In::Obj(a) => a.clone(),
            _ => Ref::NULL,
        }
    }
    /// Where the object in it lies.
    pub(crate) fn held(&self) -> Option<usize> {
        match &self.0 {
            In::Obj(a) => Some(a.ref_id()),
            _ => None,
        }
    }
    pub fn ref_id(&self) -> usize {
        match &self.0 {
            In::Obj(a) => a.ref_id(),
            _ => self.hash_code() as usize,
        }
    }
}
/// The same thing. Numbers and words are the same when they look the same.
impl PartialEq for Any {
    fn eq(&self, o: &Any) -> bool {
        match (&self.0, &o.0) {
            (In::None, In::None) => true,
            (In::Obj(a), In::Obj(b)) => a == b,
            (In::Int(a), In::Int(b)) => a == b,
            (In::Num(a), In::Num(b)) => Key::same(a, b),
            (In::Bool(a), In::Bool(b)) => a == b,
            (In::Text(a), In::Text(b)) => a == b,
            (In::Kind(a, s, _), In::Kind(b, t, _)) => a == b && s == t,
            (In::Odd(a), In::Odd(b)) => Arc::ptr_eq(a, b) || a.equal(&**b),
            _ => false,
        }
    }
}
impl Key for Any {
    fn hash(&self) -> i32 {
        self.hash_code()
    }
    fn same(&self, o: &Self) -> bool {
        if self.is_null() { o.is_null() } else { self.equals(o) }
    }
    fn order(&self, o: &Self) -> i32 {
        match (&self.0, &o.0) {
            (In::Text(a), In::Text(b)) => a.compare_to(b),
            (In::Kind(a, ..), In::Kind(b, ..)) => *a as i32 - *b as i32,
            _ => crate::num::compare(self.number(), o.number()),
        }
    }
}
impl Say for Any {
    fn say_to(&self, to: &mut String) {
        match &self.0 {
            In::None => to.push_str("null"),
            In::Obj(a) => a.say_to(to),
            In::Int(i) => i.say_to(to),
            In::Num(d) => d.say_to(to),
            In::Bool(b) => b.say_to(to),
            In::Text(s) => s.say_to(to),
            In::Kind(i, _, n) => to.push_str(n[*i as usize]),
            In::Odd(o) => o.text(to),
        }
    }
}
impl Parted for Any {
    fn part(&self) -> Part {
        match &self.0 {
            In::Int(i) => i.part(),
            In::Num(d) => d.part(),
            _ => Part::Text(self.to_str().as_str().into()),
        }
    }
}
impl Weakly for Any {
    fn object(&self) -> Ref<Blank> {
        match &self.0 {
            In::Obj(a) => a.clone(),
            _ => Ref::NULL,
        }
    }
    fn from_object(o: Ref<Blank>) -> Self {
        Any(In::Obj(o))
    }
}
impl Thing for Any {
    fn wrap(self) -> Any {
        self
    }
    fn unwrap(a: &Any) -> Option<Any> {
        Some(a.clone())
    }
    fn absent() -> Any {
        Any::NULL
    }
}
impl<T: Obj> Thing for Ref<T> {
    #[inline]
    fn wrap(self) -> Any {
        if self.is_null() { Any::NULL } else { Any(In::Obj(self.up_to::<Blank>().clone())) }
    }
    #[inline]
    fn unwrap(a: &Any) -> Option<Ref<T>> {
        match &a.0 {
            In::Obj(o) if o.is_a::<T>() => Some(o.up_to::<T>().clone()),
            _ => None,
        }
    }
    fn absent() -> Ref<T> {
        Ref::NULL
    }
}
macro_rules! small { ($($t:ty = $k:ident),*) => { $(impl Thing for $t {
    #[inline] fn wrap(self) -> Any { Any(In::$k(self)) }
    #[inline] fn unwrap(a: &Any) -> Option<$t> { if let In::$k(v) = &a.0 { Some(*v) } else { None } }
    fn absent() -> $t { crate::shared::null() }
})* }; }
small!(i32 = Int, f64 = Num, bool = Bool);
impl Thing for Str {
    fn wrap(self) -> Any {
        if self.is_null() { Any::NULL } else { Any(In::Text(self)) }
    }
    fn unwrap(a: &Any) -> Option<Str> {
        if let In::Text(v) = &a.0 { Some(v.clone()) } else { None }
    }
    fn absent() -> Str {
        Str::NULL
    }
}
macro_rules! odd { ($([$($g:tt)*] $t:ty, $null:expr, $gone:expr, $s:ident => $say:expr);* $(;)?) => { $(
    impl<$($g)*> Odd for $t {
        fn any(&self) -> &dyn std::any::Any { self }
        fn equal(&self, o: &dyn Odd) -> bool { o.any().downcast_ref::<$t>().is_some_and(|o| Key::same(self, o)) }
        fn code(&self) -> i32 { Key::hash(self) }
        fn text(&self, to: &mut String) { let $s = self; to.push_str(&$say) }
    }
    impl<$($g)*> Thing for $t {
        fn wrap(self) -> Any { #[allow(clippy::redundant_closure_call)] if ($null)(&self) { Any::NULL } else { Any(In::Odd(Arc::new(self))) } }
        fn unwrap(a: &Any) -> Option<$t> { if let In::Odd(v) = &a.0 { v.any().downcast_ref::<$t>().cloned() } else { None } }
        fn absent() -> $t { $gone }
    }
)* }; }
odd!([] i8, |_: &i8| false, crate::shared::null(), s => s.to_string(); [] i16, |_: &i16| false, crate::shared::null(), s => s.to_string(); [] i64, |_: &i64| false, crate::shared::null(), s => s.to_string();
    [] u16, |_: &u16| false, crate::shared::null(), s => Str::char(*s).to_string(); [] f32, |_: &f32| false, crate::shared::null(), s => crate::text::float(*s);
    [T: Clone + 'static] Arr<T>, |s: &Arr<T>| s.is_null(), Arr::NULL, _s => "array".to_string(); [T: Key + Say + 'static] List<T>, |s: &List<T>| s.is_null(), List::NULL, s => crate::cat!(s).to_string();
    [K: Key + 'static, V: Clone + 'static] Map<K, V>, |s: &Map<K, V>| s.is_null(), Map::NULL, _s => "table".to_string(); [T: Key + 'static] Set<T>, |s: &Set<T>| s.is_null(), Set::NULL, _s => "set".to_string();
    [T: ?Sized + 'static] crate::Fun<T>, |s: &crate::Fun<T>| s.is_null(), crate::Fun::NULL, _s => "function".to_string(); [T: 'static] crate::Task<T>, |_: &crate::Task<T>| false, Default::default(), _s => "task".to_string();
    [T: 'static] crate::Weak<T>, |_: &crate::Weak<T>| false, Default::default(), _s => "weak".to_string());
/// What a table gives, put into a value that may be nothing.
pub fn or<T: Null>(v: Option<T>) -> T::Or {
    v.map_or_else(T::none, T::some)
}
