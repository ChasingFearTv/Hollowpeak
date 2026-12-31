//! Tables and sets. What comes out of them, comes out in the order it always did: by hash, by insertion or sorted.
use crate::key::Key;
use crate::list::{List, Lock, Null};
use crate::shared::{Fun, Ref};
use crate::Var;

const NONE: u32 = u32::MAX;
struct Node<K, V> {
    hash: i32,
    kv: Option<(K, V)>,
    /// The next one in the same place of the table, and the neighbours in order of insertion.
    next: u32,
    before: u32,
    after: u32,
}
#[derive(Clone, Copy, PartialEq, Default)]
enum Order {
    #[default]
    Hash,
    Insertion,
    Sorted,
}
type By<K> = Fun<dyn Fn(&K, &K) -> i32>;
struct Table<K, V> {
    order: Order,
    /// Only equal to itself: IdentityHashMap of texts and records.
    heads: Vec<u32>,
    nodes: Vec<Node<K, V>>,
    free: Vec<u32>,
    first: u32,
    last: u32,
    len: usize,
    room: usize,
    sorted: Vec<(K, V)>,
    by: By<K>,
}
fn size_for(n: usize) -> usize {
    n.max(1).next_power_of_two()
}
impl<K: Key, V: Clone> Table<K, V> {
    fn new(order: Order, room: usize) -> Self {
        Table { order, heads: vec![], nodes: vec![], free: vec![], first: NONE, last: NONE, len: 0, room: size_for(room), sorted: vec![], by: Fun::NULL }
    }
    fn spread(k: &K) -> i32 {
        let h = k.hash();
        h ^ ((h as u32) >> 16) as i32
    }
    fn at(&self, k: &K) -> Result<usize, usize> {
        self.sorted.binary_search_by(|q| if self.by.is_null() { q.0.order(k) } else { (self.by)(&q.0, k) }.cmp(&0))
    }
    fn find(&self, k: &K) -> Option<u32> {
        if self.heads.is_empty() {
            return None;
        }
        let h = Self::spread(k);
        let mut n = self.heads[h as usize & (self.heads.len() - 1)];
        while n != NONE {
            let q = &self.nodes[n as usize];
            if q.hash == h && q.kv.as_ref().unwrap().0.same(k) {
                return Some(n);
            }
            n = q.next;
        }
        None
    }
    fn get(&self, k: &K) -> Option<&V> {
        if self.order == Order::Sorted {
            return self.at(k).ok().map(|i| &self.sorted[i].1);
        }
        self.find(k).map(|n| &self.nodes[n as usize].kv.as_ref().unwrap().1)
    }
    fn chain(&mut self, n: u32) {
        let m = self.heads.len() - 1;
        let b = self.nodes[n as usize].hash as usize & m;
        self.nodes[n as usize].next = NONE;
        if self.heads[b] == NONE {
            self.heads[b] = n;
            return;
        }
        let mut q = self.heads[b];
        while self.nodes[q as usize].next != NONE {
            q = self.nodes[q as usize].next;
        }
        self.nodes[q as usize].next = n;
    }
    fn grow(&mut self) {
        let all = self.walk();
        self.heads = vec![NONE; if self.heads.is_empty() { self.room } else { self.heads.len() * 2 }];
        for n in all {
            self.chain(n)
        }
    }
    /// The nodes by their places in the table.
    fn walk(&self) -> Vec<u32> {
        let mut o = Vec::with_capacity(self.len);
        for &h in &self.heads {
            let mut n = h;
            while n != NONE {
                o.push(n);
                n = self.nodes[n as usize].next;
            }
        }
        o
    }
    fn put(&mut self, k: K, v: V) -> Option<V> {
        if self.order == Order::Sorted {
            return match self.at(&k) {
                Ok(i) => Some(std::mem::replace(&mut self.sorted[i].1, v)),
                Err(i) => {
                    self.sorted.insert(i, (k, v));
                    self.len += 1;
                    None
                }
            };
        }
        if let Some(n) = self.find(&k) {
            return Some(std::mem::replace(&mut self.nodes[n as usize].kv.as_mut().unwrap().1, v));
        }
        if self.heads.is_empty() {
            self.grow();
        }
        let node = Node { hash: Self::spread(&k), kv: Some((k, v)), next: NONE, before: self.last, after: NONE };
        let n = match self.free.pop() {
            Some(n) => {
                self.nodes[n as usize] = node;
                n
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() as u32 - 1
            }
        };
        if self.last != NONE { self.nodes[self.last as usize].after = n } else { self.first = n }
        self.last = n;
        self.chain(n);
        self.len += 1;
        if self.len > self.heads.len() * 3 / 4 {
            self.grow();
        }
        None
    }
    fn remove(&mut self, k: &K) -> Option<(K, V)> {
        if self.order == Order::Sorted {
            return self.at(k).ok().map(|i| {
                self.len -= 1;
                self.sorted.remove(i)
            });
        }
        let n = self.find(k)?;
        let (hash, next, before, after) = {
            let q = &self.nodes[n as usize];
            (q.hash, q.next, q.before, q.after)
        };
        let b = hash as usize & (self.heads.len() - 1);
        if self.heads[b] == n {
            self.heads[b] = next;
        } else {
            let mut q = self.heads[b];
            while self.nodes[q as usize].next != n {
                q = self.nodes[q as usize].next;
            }
            self.nodes[q as usize].next = next;
        }
        if before != NONE { self.nodes[before as usize].after = after } else { self.first = after }
        if after != NONE { self.nodes[after as usize].before = before } else { self.last = before }
        self.free.push(n);
        self.len -= 1;
        self.nodes[n as usize].kv.take()
    }
    fn all<R>(&self, f: impl Fn(&K, &V) -> R) -> Vec<R> {
        match self.order {
            Order::Sorted => self.sorted.iter().map(|(k, v)| f(k, v)).collect(),
            Order::Hash => self
                .walk()
                .into_iter()
                .map(|n| {
                    let (k, v) = self.nodes[n as usize].kv.as_ref().unwrap();
                    f(k, v)
                })
                .collect(),
            Order::Insertion => {
                let (mut o, mut n) = (Vec::with_capacity(self.len), self.first);
                while n != NONE {
                    let q = &self.nodes[n as usize];
                    let (k, v) = q.kv.as_ref().unwrap();
                    o.push(f(k, v));
                    n = q.after;
                }
                o
            }
        }
    }
}
pub struct MapIn<K, V> {
    lock: Lock,
    t: Var<Option<Table<K, V>>>,
}
impl<K, V> Default for MapIn<K, V> {
    fn default() -> Self {
        MapIn { lock: Lock::default(), t: Var::new(None) }
    }
}
impl<K: 'static, V: 'static> crate::Obj for MapIn<K, V> {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 5, name: "java.util.HashMap", above: &[] };
    fn trace_(&self, to: &mut crate::cycles::Trace) {
        self.lock.with(|| {
            if let Some(t) = self.t.peek() {
                crate::cycles::see_all(t.nodes.iter().filter_map(|n| n.kv.as_ref()).map(|e| &e.0).chain(t.sorted.iter().map(|e| &e.0)), to);
                crate::cycles::see_all(t.nodes.iter().filter_map(|n| n.kv.as_ref()).map(|e| &e.1).chain(t.sorted.iter().map(|e| &e.1)), to);
            }
        })
    }
}
pub struct Map<K, V>(Ref<MapIn<K, V>>);
impl<K, V> Clone for Map<K, V> {
    fn clone(&self) -> Self {
        Map(self.0.clone())
    }
}
impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Map(Ref::NULL)
    }
}
impl<K, V> PartialEq for Map<K, V> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<K, V> Map<K, V> {
    pub const NULL: Map<K, V> = Map(Ref::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}
impl<K: Key + 'static, V: Clone + 'static> Map<K, V> {
    fn make(order: Order, room: usize) -> Self {
        let m = Map(Ref::alloc());
        m.0.t.set(Some(Table::new(order, room)));
        m
    }
    /// In the order of java.util.HashMap.
    pub fn new() -> Self {
        Self::make(Order::Hash, 16)
    }
    pub fn with_room(n: i32) -> Self {
        Self::make(Order::Hash, n as usize)
    }
    /// LinkedHashMap
    pub fn linked() -> Self {
        Self::make(Order::Insertion, 16)
    }
    /// TreeMap and EnumMap
    pub fn sorted() -> Self {
        Self::make(Order::Sorted, 16)
    }
    pub fn sorted_by(f: impl Fn(&K, &K) -> i32 + 'static) -> Self {
        let m = Self::sorted();
        m.with(|t| t.by = crate::fun!(f));
        m
    }
    fn room_for(n: i32) -> usize {
        (n as f32 / 0.75 + 1.) as usize
    }
    pub fn copy(&self) -> Self {
        Self::make(Order::Hash, Self::room_for(self.size())).filled(self)
    }
    pub fn copy_linked(&self) -> Self {
        Self::make(Order::Insertion, Self::room_for(self.size())).filled(self)
    }
    pub fn copy_sorted(&self) -> Self {
        Self::sorted().filled(self)
    }
    fn filled(self, o: &Self) -> Self {
        self.put_all(o);
        self
    }
    /// Map.of and Map.ofEntries: nothing may depend on their order.
    pub fn of<const N: usize>(l: [(K, V); N]) -> Self {
        let m = Self::linked();
        for (k, v) in l {
            m.put_quiet(k, v)
        }
        m
    }
    #[inline]
    fn with<R>(&self, f: impl FnOnce(&mut Table<K, V>) -> R) -> R {
        let m = &*self.0;
        m.lock.with(|| f(unsafe { (*m.t.as_ptr()).as_mut().unwrap_unchecked() }))
    }
    pub fn size(&self) -> i32 {
        self.with(|t| t.len as i32)
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    pub fn find(&self, k: &K) -> Option<V> {
        self.with(|t| t.get(k).cloned())
    }
    pub fn contains_key(&self, k: &K) -> bool {
        self.with(|t| t.get(k).is_some())
    }
    pub fn get_or_default(&self, k: &K, v: V) -> V {
        self.find(k).unwrap_or(v)
    }
    /// `put` where nobody asks what was there.
    pub fn put_quiet(&self, k: K, v: V) {
        let old = self.with(|t| t.put(k, v));
        drop(old)
    }
    pub fn put_all(&self, o: &Self) {
        for (k, v) in o.pairs() {
            self.put_quiet(k, v)
        }
    }
    pub fn take(&self, k: &K) -> Option<V> {
        let old = self.with(|t| t.remove(k));
        old.map(|q| q.1)
    }
    pub fn clear(&self) {
        let old = self.with(|t| {
            let mut n = Table::new(t.order, if t.heads.is_empty() { t.room } else { t.heads.len() });
            n.by = t.by.clone();
            std::mem::replace(t, n)
        });
        drop(old)
    }
    pub fn compute_if_absent(&self, k: K, f: impl FnOnce(&K) -> V) -> V {
        if let Some(v) = self.find(&k) {
            return v;
        }
        let v = f(&k);
        // somebody else may have been faster
        self.with(|t| match t.get(&k) {
            Some(v) => v.clone(),
            None => {
                t.put(k, v.clone());
                v
            }
        })
    }
    pub fn merge(&self, k: K, v: V, f: impl FnOnce(&V, &V) -> V) -> V {
        let n = match self.find(&k) {
            Some(o) => f(&o, &v),
            None => v,
        };
        self.put_quiet(k, n.clone());
        n
    }
    pub fn entries(&self) -> Entries<K, V> {
        Entries(self.clone())
    }
    fn pairs(&self) -> Vec<(K, V)> {
        self.with(|t| t.all(|k, v| (k.clone(), v.clone())))
    }
    pub fn ref_id(&self) -> usize {
        self.0.ref_id()
    }
    pub fn keys(&self) -> List<K> {
        List::from_vec(self.with(|t| t.all(|k, _| k.clone())))
    }
    pub fn values(&self) -> List<V> {
        List::from_vec(self.with(|t| t.all(|_, v| v.clone())))
    }
    /// Takes out whatever has such a value: values().removeIf.
    pub fn remove_values(&self, f: impl Fn(&V) -> bool) -> bool {
        let mut any = false;
        for (k, v) in self.pairs() {
            if f(&v) {
                any = true;
                self.take(&k);
            }
        }
        any
    }
    pub fn for_each(&self, f: impl Fn(&K, &V)) {
        for (k, v) in self.pairs() {
            f(&k, &v)
        }
    }
    pub fn replace_all(&self, f: impl Fn(&K, &V) -> V) {
        for (k, v) in self.pairs() {
            let n = f(&k, &v);
            self.put_quiet(k, n)
        }
    }
    /// entrySet().removeIf
    pub fn remove_entries(&self, f: impl Fn(&K, &V) -> bool) -> bool {
        let mut yes = false;
        for (k, v) in self.pairs() {
            if f(&k, &v) {
                yes = true;
                self.take(&k);
            }
        }
        yes
    }
    /// The largest key that is not above this one.
    pub fn floor_entry(&self, k: &K) -> Entry<K, V> {
        let e = self.with(|t| {
            let i = match t.at(k) {
                Ok(i) => i + 1,
                Err(i) => i,
            };
            (i > 0).then(|| t.sorted[i - 1].clone())
        });
        Entry(e.map(|(k, v)| std::sync::Arc::new((self.clone(), k, Var::new(v)))))
    }
}
impl<K: Key + 'static, V: Clone + Null + 'static> Map<K, V> {
    fn or(v: Option<V>) -> V::Or {
        v.map_or_else(V::none, V::some)
    }
    /// What lies there, or null.
    pub fn get(&self, k: &K) -> V::Or {
        Self::or(self.find(k))
    }
    pub fn put(&self, k: K, v: V) -> V::Or {
        Self::or(self.with(|t| t.put(k, v)))
    }
    pub fn put_if_absent(&self, k: K, v: V) -> V::Or {
        Self::or(self.with(|t| match t.get(&k) {
            Some(v) => Some(v.clone()),
            None => {
                t.put(k, v);
                None
            }
        }))
    }
    pub fn remove(&self, k: &K) -> V::Or {
        Self::or(self.take(k))
    }
}
impl<K: Key + 'static, V: Key + 'static> Map<K, V> {
    pub fn contains_value(&self, v: &V) -> bool {
        self.values().contains(v)
    }
    /// remove(key, value)
    pub fn remove_pair(&self, k: &K, v: &V) -> bool {
        let old = self.with(|t| if t.get(k).is_some_and(|q| q.same(v)) { t.remove(k) } else { None });
        old.is_some()
    }
    /// replace(key, was, now)
    pub fn replace(&self, k: &K, was: &V, now: V) -> bool {
        self.with(|t| {
            let yes = t.get(k).is_some_and(|q| q.same(was));
            if yes {
                t.put(k.clone(), now);
            }
            yes
        })
    }
}

/// Each thing once.
pub struct Set<T>(Map<T, ()>);
impl<T> Clone for Set<T> {
    fn clone(&self) -> Self {
        Set(self.0.clone())
    }
}
impl<T> Default for Set<T> {
    fn default() -> Self {
        Set(Map::default())
    }
}
impl<T> PartialEq for Set<T> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> Set<T> {
    pub const NULL: Set<T> = Set(Map::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}
impl<T: Key + 'static> Set<T> {
    pub fn new() -> Self {
        Set(Map::new())
    }
    pub fn linked() -> Self {
        Set(Map::linked())
    }
    /// TreeSet and EnumSet
    pub fn sorted() -> Self {
        Set(Map::sorted())
    }
    pub fn sorted_by(f: impl Fn(&T, &T) -> i32 + 'static) -> Self {
        Set(Map::sorted_by(f))
    }
    pub fn of<const N: usize>(l: [T; N]) -> Self {
        let s = Set::linked();
        s.add_all(l);
        s
    }
    fn filled(self, l: impl IntoIterator<Item = T>) -> Self {
        self.add_all(l);
        self
    }
    /// new HashSet<>(l)
    pub fn copy(l: impl IntoIterator<Item = T>) -> Self {
        let l: Vec<T> = l.into_iter().collect();
        Set(Map::with_room(((l.len() as f32 / 0.75) as i32 + 1).max(16))).filled(l)
    }
    pub fn copy_linked(l: impl IntoIterator<Item = T>) -> Self {
        Set::linked().filled(l)
    }
    pub fn copy_sorted(l: impl IntoIterator<Item = T>) -> Self {
        Set::sorted().filled(l)
    }
    pub fn size(&self) -> i32 {
        self.0.size()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn add(&self, e: T) -> bool {
        self.0.with(|t| {
            let new = t.get(&e).is_none();
            if new {
                t.put(e, ());
            }
            new
        })
    }
    pub fn add_all(&self, l: impl IntoIterator<Item = T>) -> bool {
        let mut yes = false;
        for e in l {
            yes |= self.add(e);
        }
        yes
    }
    pub fn contains(&self, e: &T) -> bool {
        self.0.contains_key(e)
    }
    pub fn contains_all(&self, l: impl IntoIterator<Item = T>) -> bool {
        l.into_iter().all(|e| self.contains(&e))
    }
    pub fn remove(&self, e: &T) -> bool {
        self.0.take(e).is_some()
    }
    pub fn clear(&self) {
        self.0.clear()
    }
    pub fn to_list(&self) -> List<T> {
        self.0.keys()
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.0.keys().to_vec()
    }
    pub fn to_arr(&self) -> crate::Arr<T> {
        self.0.keys().to_arr()
    }
    pub fn iter(&self) -> std::vec::IntoIter<T> {
        self.to_vec().into_iter()
    }
    pub fn for_each(&self, f: impl Fn(&T)) {
        self.iter().for_each(|e| f(&e))
    }
    pub fn remove_if(&self, f: impl Fn(&T) -> bool) -> bool {
        self.0.remove_entries(|k, _| f(k))
    }
}
impl<T: Key + 'static> IntoIterator for &Set<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<T: Key + crate::Say + 'static> crate::Say for Set<T> {
    fn say_to(&self, to: &mut String) {
        self.to_list().say_to(to)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order() {
        let m: Map<i32, i32> = Map::new();
        for i in [100, 17, 1, 33, 16] {
            m.put(i, i);
        }
        // as java.util.HashMap gives them: places 0 1 1 1 4 of 16
        assert_eq!(m.keys().to_vec(), [16, 17, 1, 33, 100]);
    }
}

/// A key and what lies under it. Setting the value sets it in the table.
pub struct Entry<K, V>(Option<std::sync::Arc<(Map<K, V>, K, Var<V>)>>);
unsafe impl<K, V> Send for Entry<K, V> {}
unsafe impl<K, V> Sync for Entry<K, V> {}
impl<K, V> Clone for Entry<K, V> {
    fn clone(&self) -> Self {
        Entry(self.0.clone())
    }
}
impl<K, V> Default for Entry<K, V> {
    fn default() -> Self {
        Entry(None)
    }
}
impl<K: Key + 'static, V: Clone + 'static> Entry<K, V> {
    pub const NULL: Entry<K, V> = Entry(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn of(&self) -> &(Map<K, V>, K, Var<V>) {
        self.0.as_ref().map_or_else(|| crate::shared::null(), |e| e)
    }
    pub fn get_key(&self) -> K {
        self.of().1.clone()
    }
    pub fn get_value(&self) -> V {
        self.of().2.get()
    }
    pub fn set_value(&self, v: V) -> V {
        let e = self.of();
        let old = e.2.get();
        e.2.set(v.clone());
        e.0.put_quiet(e.1.clone(), v);
        old
    }
    pub(crate) fn take_out(&self) {
        let e = self.of();
        e.0.take(&e.1);
    }
}
/// entrySet()
pub struct Entries<K, V>(Map<K, V>);
impl<K: Key + 'static, V: Clone + 'static> Entries<K, V> {
    pub fn to_vec(&self) -> Vec<Entry<K, V>> {
        self.0.pairs().into_iter().map(|(k, v)| Entry(Some(std::sync::Arc::new((self.0.clone(), k, Var::new(v)))))).collect()
    }
    pub fn iter(&self) -> std::vec::IntoIter<Entry<K, V>> {
        self.to_vec().into_iter()
    }
    pub fn to_list(&self) -> List<Entry<K, V>> {
        List::from_vec(self.to_vec())
    }
    pub fn size(&self) -> i32 {
        self.0.size()
    }
    pub fn remove_if(&self, f: impl Fn(&Entry<K, V>) -> bool) -> bool {
        let mut yes = false;
        for e in self.iter() {
            if f(&e) {
                yes = true;
                e.take_out()
            }
        }
        yes
    }
}
impl<K: Key + 'static, V: Clone + 'static> IntoIterator for &Entries<K, V> {
    type Item = Entry<K, V>;
    type IntoIter = std::vec::IntoIter<Entry<K, V>>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<K: Key + 'static, V: Clone + 'static> Map<K, V> {
    pub fn first_entry(&self) -> Entry<K, V> {
        self.entries().iter().next().unwrap_or(Entry(None))
    }
    pub fn last_entry(&self) -> Entry<K, V> {
        self.entries().iter().last().unwrap_or(Entry(None))
    }
}
/// keySet().iterator() and the like: taking one out takes it out of the table.
impl<T: Key + 'static> Set<T> {
    pub fn of_sorted<const N: usize>(l: [T; N]) -> Self {
        Self::copy_sorted(l)
    }
    pub fn remove_all(&self, l: impl IntoIterator<Item = T>) -> bool {
        l.into_iter().fold(false, |y, e| self.remove(&e) | y)
    }
    pub fn retain_all(&self, l: impl IntoIterator<Item = T>) -> bool {
        let l: Vec<T> = l.into_iter().collect();
        self.remove_if(|e| !l.iter().any(|q| q.same(e)))
    }
    pub fn equals(&self, o: &Set<T>) -> bool {
        self == o || self.size() == o.size() && o.iter().all(|e| self.contains(&e))
    }
    pub fn first(&self) -> T {
        self.iter().next().unwrap_or_else(|| crate::fail(crate::ExKind::Runtime, "an empty set has no first"))
    }
}
/// Two tables are the same when they hold the same, as in Java.
impl<K: Key + 'static, V: Key + 'static> Key for Map<K, V> {
    fn hash(&self) -> i32 {
        self.pairs().iter().fold(0i32, |h, (k, v)| h.wrapping_add(k.hash() ^ v.hash()))
    }
    fn same(&self, o: &Self) -> bool {
        self.equals(o)
    }
    fn order(&self, _: &Self) -> i32 {
        0
    }
}
impl<T: Key + 'static> Key for Set<T> {
    fn hash(&self) -> i32 {
        self.iter().fold(0i32, |h, k| h.wrapping_add(k.hash()))
    }
    fn same(&self, o: &Self) -> bool {
        self.equals(o)
    }
    fn order(&self, _: &Self) -> i32 {
        0
    }
}
impl<K: Key + 'static, V: Key + 'static> Map<K, V> {
    /// The same keys with values that are the same.
    pub fn equals(&self, o: &Map<K, V>) -> bool {
        self == o || !o.is_null() && self.size() == o.size() && o.pairs().iter().all(|(k, v)| self.find(k).is_some_and(|q| q.same(v)))
    }
}
impl<K: Key + crate::Say + 'static, V: Clone + crate::Say + 'static> crate::Say for Map<K, V> {
    fn say_to(&self, to: &mut String) {
        if self.is_null() {
            return to.push_str("null");
        }
        to.push('{');
        for (i, (k, v)) in self.pairs().into_iter().enumerate() {
            if i > 0 {
                to.push_str(", ")
            }
            k.say_to(to);
            to.push('=');
            v.say_to(to)
        }
        to.push('}')
    }
}
/// Map.Entry.comparingByValue
pub fn by_value<K: Key + 'static, V: Key + Clone + Null + 'static>(a: &Entry<K, V>, b: &Entry<K, V>) -> i32 {
    a.get_value().order(&b.get_value())
}
