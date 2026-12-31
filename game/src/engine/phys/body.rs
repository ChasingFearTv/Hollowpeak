#[allow(unused_imports)]
use crate::prelude::*;

/// The numbers of one creature, all in one record outside of Java's memory, so that Rust and Java read and write the same ones. Every slot has eight bytes: a
/// double, or a whole number, where yes is 1.
/// creature.rs names the same slots in the same order: change both. A record lives as long as somebody holds its Body, and its place is not used again for a
/// while after that.
#[derive(Default)]
#[repr(C)]
pub struct Body {
    /// Where the record is.
    pub at: Fin<i64>,
}
impl rt::Obj for Body {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 118, name: "engine.phys.Body", above: &[] };
}
/// What all of `Body` share.
#[derive(Default)]
pub struct BodyStatics {
    pub ALL: Fin<Seg>,
    pub maker: Vol<Fun<dyn Maker>>,
    pub things: Vol<Fun<dyn Maker>>,
}
static BODY_STATICS: rt::shared::Statics<BodyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Body {
    /// What the slots are, in order.
    pub const SLOTS: Str = s!("x y z vx vy vz w h step tall drift wet marks wallX wallZ fell slope nx ny nz hp max yaw hurt scale size stun frozen burning bleeding age dieAge hurtBy poison webbed scorched mask cuts fit dead might vis rest emerging rise wantHop seed gauss gaussed kind target hx hy hz marked pause goal tx tz cool think calmed lastX lastZ sound stuck side scared thrower last routed hopT flee mate chat trust npcKey jumpCd role castT furious outlaw left rooted slumber fedBy nap lizard bow turnT fed lured warned watched bend bendT crossing called lord leap power feat haste hits bit combo throwT leapX leapZ swim_in swim_under swim_bite swim_look swim_shoreX swim_shoreZ swim_splash facts den place marchX marchZ");
    /// The slots of a thing on the ground, see items.rs.
    pub const THING: Str = s!("x y z vx vy vz age spin lift rest show id n max plain smells gone ");
    pub const SMALL: i32 = 24;
    /// Slots of a record, more than have names.
    pub const NUMBERS: i32 = 160;
    #[inline]
    pub fn st() -> &'static BodyStatics { BODY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BodyStatics) {
        Fin::init(&st.ALL, Seg::NULL.sized(i64::MAX));
        st.maker.set(Fun::of(std::sync::Arc::new(Pages::new(Body::NUMBERS))));
        st.things.set(Fun::of(std::sync::Arc::new(Pages::new(Body::SMALL))));
    }
    pub fn new() -> Ref<Body> {
        let it = Ref::<Body>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.construct_1(&Body::st().maker.get()); }
    pub fn new_1(m: &Fun<dyn Maker>) -> Ref<Body> {
        let it = Ref::<Body>::alloc(); it.construct_1(m); it
    }
    pub fn construct_1(&self, m: &Fun<dyn Maker>) {
        let r: i64 = { Fin::init(&self.at, m.make()); self.at.get() };
        rt::shared::when_gone(&me(self), &{
            let m = m.clone();
            fun!(move || { m.give(r); })
        });
    }
    pub fn number(r: i64, i: i32) -> f64 { Body::st().ALL.get(rt::seg::DOUBLE, r + i as i64 * 8) }
    pub fn number_3(r: i64, i: i32, v: f64) -> f64 {
        Body::st().ALL.set(rt::seg::DOUBLE, r + i as i64 * 8, v);
        v
    }
    pub fn whole(r: i64, i: i32) -> i64 { Body::st().ALL.get(rt::seg::LONG, r + i as i64 * 8) }
    pub fn whole_3(r: i64, i: i32, v: i64) -> i64 {
        Body::st().ALL.set(rt::seg::LONG, r + i as i64 * 8, v);
        v
    }
    pub fn is(r: i64, i: i32) -> bool { Body::st().ALL.get(rt::seg::LONG, r + i as i64 * 8) != 0 }
    pub fn is_3(r: i64, i: i32, v: bool) -> bool {
        Body::st().ALL.set(rt::seg::LONG, r + i as i64 * 8, (if v { 1 } else { 0 }) as i64);
        v
    }
    /// One bit of the marks of a Mover.
    pub fn mark(r: i64, bit: i32) -> bool { Body::whole(r, 12) & bit as i64 != 0 }
    pub fn mark_3(r: i64, bit: i32, v: bool) -> bool {
        let k: i64 = Body::whole(r, 12);
        Body::whole_3(r, 12, if v { k | bit as i64 } else { k & !bit as i64 });
        v
    }
}

/// Hands out empty records and takes them back. Core puts Rust in this place.
pub trait Maker {
    /// Shows what it holds, see cycles.rs.
    fn seen_(&self, _to: &mut rt::cycles::Trace) {}
    fn make(&self) -> i64;
    fn give(&self, at: i64);
}

/// Without Rust: pages of records that stay until the end.
#[derive(Default)]
#[repr(C)]
pub struct Pages {
    pub numbers: Fin<i32>,
    pub next: Var<i64>,
    pub end: Var<i64>,
    pub free: Fin<Deque<i64>>,
    pub lock_: Monitor,
}
impl rt::Obj for Pages {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 120, name: "engine.phys.Body$Pages", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.free, to); }
}
impl Maker for Ref<Pages> {
    fn seen_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(self, to) }
    fn make(&self) -> i64 { (**self).make() }
    fn give(&self, at: i64) { (**self).give(at) }
}
#[allow(dead_code)]
impl Pages {
    pub fn new(numbers: i32) -> Ref<Pages> {
        let it = Ref::<Pages>::alloc(); it.construct(numbers); it
    }
    pub fn construct(&self, numbers: i32) {
        Fin::init(&self.free, Deque::new());
        Fin::init(&self.numbers, numbers);
    }
    pub fn make(&self) -> i64 {
        let _in = self.lock_.enter();
        let size: i64 = self.numbers.get() as i64 * 8;
        if self.free.size() > 1024 {
            let r: i64 = self.free.poll().unwrap_or_else(|| rt::shared::null());
            Body::st().ALL.part(r, size).fill(0_i8);
            return r;
        }
        if self.next.get() == self.end.get() {
            self.next.set(Seg::room(size * 256).address());
            self.end.set(self.next.get() + size * 256);
        }
        let r: i64 = self.next.get();
        self.next.add(size);
        r
    }
    pub fn give(&self, at: i64) {
        let _in = self.lock_.enter();
        self.free.add(at);
    }
}

