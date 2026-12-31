#[allow(unused_imports)]
use crate::prelude::*;

/// Bends skeletons and places them in the world with something faster than this package, if the game brings it (see hp.Bones). Everything goes over as plain
/// lists of numbers.
/// The Java beside each call does the same and is used when there is none, or when it answers false: change both.
#[derive(Default)]
#[repr(C)]
pub struct Solver { pub gaits: Var<Any>, }
impl rt::Obj for Solver {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 60, name: "engine.anim.Solver", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.gaits, to); }
}
/// What all of `Solver` share.
#[derive(Default)]
pub struct SolverStatics {
    /// Null: this package does everything itself.
    pub core: Vol<Ref<Solver>>,
    pub NONE: Fin<Any>,
    pub PERSON: Fin<Arr<Str>>,
    pub QUAD: Fin<Arr<Str>>,
    pub LIES: Fin<Arr<Str>>,
    pub CRAWLER: Fin<Arr<Str>>,
}
static SOLVER_STATICS: rt::shared::Statics<SolverStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Solver {
    /// Numbers per bone, see table.
    pub const WIDE: i32 = 22;
    /// How many numbers Travel has.
    pub const TRAVEL: i32 = 14;
    #[inline]
    pub fn st() -> &'static SolverStatics { SOLVER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SolverStatics) {
        Fin::init(&st.NONE, Any::fresh());
        Fin::init(&st.PERSON, arr![s!("hips"), s!("spine"), s!("chest"), s!("head"), s!("armL"), s!("foreL"), s!("handL"), s!("armR"), s!("foreR"),
            s!("handR"), s!("legL"), s!("shinL"), s!("footL"), s!("legR"), s!("shinR"), s!("footR")]);
        Fin::init(&st.QUAD, arr![s!("hips"), s!("chest"), s!("neck"), s!("head"), s!("hindL"), s!("hindloL"), s!("hindftL"), s!("hindR"), s!("hindloR"),
            s!("hindftR"), s!("foreL"), s!("foreloL"), s!("foreftL"), s!("foreR"), s!("foreloR"), s!("foreftR")]);
        Fin::init(&st.LIES, arr![s!("head"), s!("chest"), s!("armL"), s!("armR"), s!("spine"), s!("legL"), s!("legR")]);
        Fin::init(&st.CRAWLER, arr![s!("hips"), s!("belly"), s!("head"), s!("jawL"), s!("jawR")]);
    }
    pub fn construct(&self) {}
    /// What the solver keeps of a skeleton, or null when it cannot use it.
    pub fn rig(&self, table: &Arr<f64>, ids: &Arr<i32>, hand: f64) -> Any {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.rig_own(table, ids, hand); }
        self.rig_own(table, ids, hand)
    }
    fn rig_own(&self, table: &Arr<f64>, ids: &Arr<i32>, hand: f64) -> Any { unreachable!() }
    pub fn bend(&self, rig: &Any, c: &Arr<f64>, with: &Arr<f64>, out: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.bend_own(rig, c, with, out); }
        self.bend_own(rig, c, with, out)
    }
    fn bend_own(&self, rig: &Any, c: &Arr<f64>, with: &Arr<f64>, out: &Arr<f64>) -> bool { unreachable!() }
    pub fn quad(&self, rig: &Any, build: &Arr<f64>, state: &Arr<f64>, dt: f64, out: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.quad_own(rig, build, state, dt, out); }
        self.quad_own(rig, build, state, dt, out)
    }
    fn quad_own(&self, rig: &Any, build: &Arr<f64>, state: &Arr<f64>, dt: f64, out: &Arr<f64>) -> bool { unreachable!() }
    pub fn crawl(&self, rig: &Any, build: &Arr<f64>, state: &Arr<f64>, dt: f64, out: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.crawl_own(rig, build, state, dt, out); }
        self.crawl_own(rig, build, state, dt, out)
    }
    fn crawl_own(&self, rig: &Any, build: &Arr<f64>, state: &Arr<f64>, dt: f64, out: &Arr<f64>) -> bool { unreachable!() }
    pub fn hands(&self, state: &Arr<f64>, asked: &Arr<f64>, out: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.hands_own(state, asked, out); }
        self.hands_own(state, asked, out)
    }
    fn hands_own(&self, state: &Arr<f64>, asked: &Arr<f64>, out: &Arr<f64>) -> bool { unreachable!() }
    pub fn ease(&self, rig: &Any, q: &Arr<f64>, kept: &Arr<f64>, most: f64) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.ease_own(rig, q, kept, most); }
        self.ease_own(rig, q, kept, most)
    }
    fn ease_own(&self, rig: &Any, q: &Arr<f64>, kept: &Arr<f64>, most: f64) -> bool { unreachable!() }
    pub fn place(&self, rig: &Any, q: &Arr<f64>, root: &Arr<f64>, where_: &Arr<f64>, joint: &Arr<f64>, size: &Arr<f64>, had: &Arr<f64>, wq: &Arr<f64>,
        wp: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.place_own(rig, q, root, where_, joint, size, had, wq, wp); }
        self.place_own(rig, q, root, where_, joint, size, had, wq, wp)
    }
    fn place_own(&self, rig: &Any, q: &Arr<f64>, root: &Arr<f64>, where_: &Arr<f64>, joint: &Arr<f64>, size: &Arr<f64>, had: &Arr<f64>, wq: &Arr<f64>,
        wp: &Arr<f64>) -> bool { unreachable!() }
    pub fn skin(&self, rig: &Any, wq: &Arr<f64>, wp: &Arr<f64>, eye: &Arr<f64>, size: &Arr<f64>, shape: &Arr<f64>, sway: &Arr<f64>, out: &Arr<f32>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.skin_own(rig, wq, wp, eye, size, shape, sway, out); }
        self.skin_own(rig, wq, wp, eye, size, shape, sway, out)
    }
    fn skin_own(&self, rig: &Any, wq: &Arr<f64>, wp: &Arr<f64>, eye: &Arr<f64>, size: &Arr<f64>, shape: &Arr<f64>, sway: &Arr<f64>,
        out: &Arr<f32>) -> bool { unreachable!() }
    /// A movement: its times and key poses.
    pub fn clip(&self, t: &Arr<f64>, k: &Arr<f64>) -> Any {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.clip_own(t, k); }
        self.clip_own(t, k)
    }
    fn clip_own(&self, t: &Arr<f64>, k: &Arr<f64>) -> Any { unreachable!() }
    pub fn at_3(&self, clip: &Any, x: f64, out: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.at_3_own(clip, x, out); }
        self.at_3_own(clip, x, out)
    }
    fn at_3_own(&self, clip: &Any, x: f64, out: &Arr<f64>) -> bool { unreachable!() }
    /// Six ways to stand, three to sit, walk, run, float and swim.
    pub fn set_gaits(&self, clips: &Arr<Any>) -> Any {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.set_gaits_own(clips); }
        self.set_gaits_own(clips)
    }
    fn set_gaits_own(&self, clips: &Arr<Any>) -> Any { unreachable!() }
    /// A fighting style: how many light, heavy, sprinting and airborne moves, their clips and five numbers of each.
    pub fn style(&self, ready: &Arr<f64>, guard: &Arr<f64>, speed: f64, many: &Arr<i32>, clips: &Arr<Any>, numbers: &Arr<f64>) -> Any {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.style_own(ready, guard, speed, many, clips, numbers); }
        self.style_own(ready, guard, speed, many, clips, numbers)
    }
    fn style_own(&self, ready: &Arr<f64>, guard: &Arr<f64>, speed: f64, many: &Arr<i32>, clips: &Arr<Any>, numbers: &Arr<f64>) -> Any { unreachable!() }
    pub fn fight(&self, gaits: &Any, style: &Any, attack: &Any, act: &Any, dodge: &Any, fighter: &Arr<f64>, flow: &Arr<f64>, out: &Arr<f64>, dt: f64) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.fight_own(gaits, style, attack, act, dodge, fighter, flow, out, dt); }
        self.fight_own(gaits, style, attack, act, dodge, fighter, flow, out, dt)
    }
    fn fight_own(&self, gaits: &Any, style: &Any, attack: &Any, act: &Any, dodge: &Any, fighter: &Arr<f64>, flow: &Arr<f64>, out: &Arr<f64>,
        dt: f64) -> bool { unreachable!() }
    pub fn travel(&self, gaits: &Any, travel: &Arr<f64>, stance: &Arr<f64>, out: &Arr<f64>) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.travel_own(gaits, travel, stance, out); }
        self.travel_own(gaits, travel, stance, out)
    }
    fn travel_own(&self, gaits: &Any, travel: &Arr<f64>, stance: &Arr<f64>, out: &Arr<f64>) -> bool { unreachable!() }
    /// Tails, hair and capes of one body; lies: the bones hair and capes lie on, see LIES.
    pub fn soft(&self, rig: &Any, lies: &Arr<i32>, t: f64) -> Any {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.soft_own(rig, lies, t); }
        self.soft_own(rig, lies, t)
    }
    fn soft_own(&self, rig: &Any, lies: &Arr<i32>, t: f64) -> Any { unreachable!() }
    pub fn soft_9(&self, soft: &Any, rig: &Any, air: &Arr<f64>, fresh: bool, q: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, had: &Arr<f64>, quick: f64) -> bool {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.soft_9_own(soft, rig, air, fresh, q, wq, wp, had, quick); }
        self.soft_9_own(soft, rig, air, fresh, q, wq, wp, had, quick)
    }
    fn soft_9_own(&self, soft: &Any, rig: &Any, air: &Arr<f64>, fresh: bool, q: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, had: &Arr<f64>,
        quick: f64) -> bool { unreachable!() }
    /// The flesh of one body.
    pub fn flesh(&self, rig: &Any) -> Any {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.flesh_own(rig); }
        self.flesh_own(rig)
    }
    fn flesh_own(&self, rig: &Any) -> Any { unreachable!() }
    /// Gives how far the farthest part has moved.
    pub fn flesh_9(&self, flesh: &Any, rig: &Any, how: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, wide: &Arr<f64>, shape: &Arr<f64>, weight: &Arr<f64>,
        out: &Arr<f64>) -> f64 {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.flesh_9_own(flesh, rig, how, wq, wp, wide, shape, weight, out); }
        self.flesh_9_own(flesh, rig, how, wq, wp, wide, shape, weight, out)
    }
    fn flesh_9_own(&self, flesh: &Any, rig: &Any, how: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, wide: &Arr<f64>, shape: &Arr<f64>, weight: &Arr<f64>,
        out: &Arr<f64>) -> f64 { unreachable!() }
    /// 1 when it hits, 0 when not, -1 when Java has to look.
    pub fn hit(&self, rig: &Any, wq: &Arr<f64>, wp: &Arr<f64>, line: &Arr<f64>, sweep: bool, mask: i32, out: &Arr<f64>) -> i32 {
        if let Some(it) = rt::shared::under::<_, Bones>(self) { return it.hit_own(rig, wq, wp, line, sweep, mask, out); }
        self.hit_own(rig, wq, wp, line, sweep, mask, out)
    }
    fn hit_own(&self, rig: &Any, wq: &Arr<f64>, wp: &Arr<f64>, line: &Arr<f64>, sweep: bool, mask: i32, out: &Arr<f64>) -> i32 { unreachable!() }
    pub fn put(s: &Ref<motion::Travel>, o: &Arr<f64>, i: i32) {
        o.set(i, s.left.get());
        o.set(i + 1, s.forward.get());
        o.set(i + 2, s.turn.get());
        o.set(i + 3, s.vy.get());
        o.set(i + 4, s.phase.get());
        o.set(i + 5, s.time.get());
        o.set(i + 6, s.seed.get());
        o.set(i + 7, s.crouch.get());
        o.set(i + 8, s.landing.get());
        o.set(i + 9, s.seat.get());
        o.set(i + 10, s.seat_y.get());
        o.set(i + 11, s.air.get());
        o.set(i + 12, s.ready.get());
        o.set(i + 13, ((if s.steady.get() { 1 } else { 0 }) | (if s.full.get() { 2 } else { 0 }) | (if s.doze.get() { 4 } else { 0 }) | (if s.ground.get() { 8 } else { 0 }) | (if s.swim.get() { 16 } else { 0 }) | (if s.climb.get() { 32 } else { 0 }) | (if s.glide.get() { 64 } else { 0 })) as f64);
    }
    /// What a step changes.
    pub fn get(s: &Ref<motion::Travel>, o: &Arr<f64>, i: i32) {
        s.phase.set(o[i + 4]);
        s.time.set(o[i + 5]);
        s.landing.set(o[i + 8]);
        s.air.set(o[i + 11]);
        s.ready.set(o[i + 12]);
    }
    /// The movements that getting around is made of.
    pub fn gaits(&self) -> Any {
        if self.gaits.peek().is_null() {
            let o: Arr<Any> = Arr::<Any>::new(13);
            let mut n: i32 = 0;
            for s in arr![s!("stand1"), s!("stand2"), s!("stand5"), s!("stand3"), s!("stand6"), s!("stand4"), s!("sit1"), s!("sit2"), s!("sit3"), s!("walk"),
                s!("run"), s!("float"), s!("swim")].iter() {
                let c: Ref<motion::Clip> = Moves::look(&s);
                o.set(rt::num::inc(&mut n), if c.is_null() { Any::NULL } else { self.of(&c) });
            }
            self.gaits.set(self.set_gaits(&o));
        }
        self.gaits.get()
    }
    pub fn of(&self, c: &Ref<motion::Clip>) -> Any {
        if c.core.peek().is_null() || c.core_of.get() != me(self) {
            c.core.set(c.handed(&me(self)));
            c.core_of.set(me(self));
        }
        c.core.get()
    }
    /// The skeleton as the solver knows it, handed over when it is first needed.
    pub fn of_1(&self, r: &Ref<Rig>) -> Any {
        if r.core.peek().is_null() || r.core_of.get() != me(self) || r.core_size.get() != r.size() {
            let o: Any = self.rig(&Solver::table(r), &Solver::ids(r), r.hand.get());
            r.core.set(if o.is_null() { Solver::st().NONE.clone() } else { o.clone() });
            r.core_of.set(me(self));
            r.core_size.set(r.size());
            r.core_ids.set(Solver::ids(r));
        }
        if r.core.get() == Solver::st().NONE { Any::NULL } else { r.core.get() }
    }
    pub fn table(r: &Ref<Rig>) -> Arr<f64> {
        let t: Arr<f64> = Arr::<f64>::new(r.size() * Solver::WIDE);
        let mut o: i32 = 0;
        for b in r.bones.look() {
            let n: Arr<f64> = Pose::lean_2(r, b);
            let kind: i32 = if b.name.starts_with(&s!("arm")) { 1 } else if b.name.starts_with(&s!("leg")) { 2 } else if b.name.starts_with(&s!("hind")) { 3 } else { 0 };
            for v in arr![b.x.get(), b.y.get(), b.z.get(), b.tx.get(), b.ty.get(), b.tz.get(), b.parent.get() as f64, b.mid.get() as f64, b.twist.get(),
                b.digit.get() as f64, ((if b.soft.get() || b.hang.get() > 0. || b.digit.get() > 0 || b.rides() { 1 } else { 0 })
                + (if b.flesh.get() { 2 } else { 0 }) + (if b.soft.get() { 4 } else { 0 })) as f64, kind as f64, if n.is_null() { 0. } else { n[0] },
                if n.is_null() { 0. } else { n[1] }, b.part.get() as f64, b.r.get(), b.hang.get(), b.drag.get(), b.pitch.get(), b.most.get(), b.tense.get(),
                b.flex.get() as f64].iter() { t.set(rt::num::inc(&mut o), v); }
        }
        t
    }
    /// The bones that a kind of body is moved by: two legs, four legs or many.
    pub fn ids(r: &Ref<Rig>) -> Arr<i32> {
        let mut n: Arr<Str> = Arr::<Str>::new(0);
        if r.find(&s!("spine")) >= 0 && r.find(&s!("armL")) >= 0 { n = Solver::st().PERSON.clone(); } else if r.find(&s!("hindL")) >= 0 { n = Solver::st().QUAD.clone(); } else if r.find(&s!("leg0L")) >= 0 {
            let mut k: i32 = 0;
            while r.find(&cat!("leg", k, "L")) >= 0 { k += 1; }
            n = Arr::<Str>::new(5 + 6 * k);
            Solver::st().CRAWLER.copy_to(0, &n, 0, 5);
            {
                let mut i: i32 = 0;
                let mut o: i32 = 5;
                while i < k {
                    for s in arr![s!("L"), s!("R")].iter() {
                        for p in arr![s!("leg"), s!("low"), s!("tip")].iter() { n.set(rt::num::inc(&mut o), cat!(p, i, s)); }
                    }
                    i += 1;
                }
            }
        }
        let ids: Arr<i32> = Arr::<i32>::new(n.len());
        for i in 0..n.len() { ids.set(i, r.find(&n[i])); }
        ids
    }
    pub fn four(a: &Arr<f64>, o: i32) -> Arr<f64> { arr![a[o], a[o + 1], a[o + 2], a[o + 3]] }
    /// Writes the turns of these bones into a pose.
    pub fn give(p: &Ref<Pose>, n: i32, q: &Arr<f64>) {
        let ids: Arr<i32> = p.rig.core_ids.get();
        for i in 0..n { p.q.set(ids[i], Solver::four(q, i * 4)); }
    }
    pub fn flat(a: &Arr<Arr<f64>>, wide: i32, into: &Arr<f64>, none: &Arr<f64>) -> Arr<f64> {
        let mut into = into.clone();
        if a.is_null() { return Arr::NULL; }
        if into.is_null() { into = Arr::<f64>::new(a.len() * wide); }
        for i in 0..a.len() { (if a[i].is_null() { none.clone() } else { a[i].clone() }).copy_to(0, &into, i * wide, wide); }
        into.clone()
    }
}

