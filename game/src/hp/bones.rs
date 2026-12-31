#[allow(unused_imports)]
use crate::prelude::*;

/// Skeletons bent and placed by Rust, see core/src/anim.
#[derive(Default)]
#[repr(C)]
pub struct Bones { pub base: Solver, }
impl std::ops::Deref for Bones { type Target = Solver; #[inline] fn deref(&self) -> &Solver { &self.base } }
impl rt::Obj for Bones {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 146, name: "hp.Bones", above: &[60] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::Obj::trace_(&self.base, to); }
}
/// What all of `Bones` share.
#[derive(Default)]
pub struct BonesStatics {
    pub told: Var<bool>,
    /// Styles and ways of walking are made once and stay, together with their clips.
    pub STAY: Fin<List<Arr<Any>>>,
}
static BONES_STATICS: rt::shared::Statics<BonesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Bones {
    #[inline]
    pub fn st() -> &'static BonesStatics { BONES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BonesStatics) { Fin::init(&st.STAY, List::new()); }
    #[inline]
    pub fn sup(&self) -> &Solver { &self.base }
    pub fn new() -> Ref<Bones> {
        let it = Ref::<Bones>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.base.construct(); }
    fn kept(s: &Seg, free: fn(usize)) -> Any {
        let k = Kept::new(s); let at = s.address() as usize; rt::shared::when_gone(&k, &fun!(move || free(at))); Any::of(k)
    }
    pub fn of_ds(a: &Arr<f64>) -> Seg { if a.is_null() { Seg::NULL } else { Seg::of(a) } }
    pub fn at(r: &Any) -> Seg { r.take::<Ref<Kept>>().at.clone() }
    pub fn fine(r: i32) -> bool {
        if r != 1 && !Bones::st().told.get() {
            Bones::st().told.set(true);
            Log::error(&s!("a body is moved with Java"), &Ex::NULL);
        }
        r == 1
    }
    pub fn hold(r: &Any) { (); }
    pub fn rig_own(&self, table: &Arr<f64>, ids: &Arr<i32>, hand: f64) -> Any {
        let at = unsafe {
            crate::native::hp_rig(Bones::of_ds(table).ptr() as _, table.len() / Solver::WIDE, Seg::of(ids).ptr() as _, ids.len(), hand)
        } as usize;
        if at == 0 { Ex::text(ExKind::IllegalState, &s!("the simulation refuses this skeleton")).throw(); }
        Bones::kept(&Seg::at(at), |a| unsafe { crate::native::hp_rig_free(a as _) })
    }
    pub fn bend_own(&self, r: &Any, c: &Arr<f64>, with: &Arr<f64>, out: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_bend(Bones::at(r).ptr() as _, Bones::of_ds(c).ptr() as _, Bones::of_ds(with).ptr() as _, Bones::of_ds(out).ptr() as _)
            }) as i32);
        }
    }
    pub fn quad_own(&self, r: &Any, build: &Arr<f64>, state: &Arr<f64>, dt: f64, out: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_quad(Bones::at(r).ptr() as _, Bones::of_ds(build).ptr() as _, Bones::of_ds(state).ptr() as _, dt as _,
                    Bones::of_ds(out).ptr() as _)
            }) as i32);
        }
    }
    pub fn crawl_own(&self, r: &Any, build: &Arr<f64>, state: &Arr<f64>, dt: f64, out: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_crawl(Bones::at(r).ptr() as _, Bones::of_ds(build).ptr() as _, Bones::of_ds(state).ptr() as _, dt as _,
                    Bones::of_ds(out).ptr() as _, (out.len() / 4) as _)
            }) as i32);
        }
    }
    pub fn hands_own(&self, state: &Arr<f64>, asked: &Arr<f64>, out: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_hands(Bones::of_ds(state).ptr() as _, Bones::of_ds(asked).ptr() as _, Bones::of_ds(out).ptr() as _)
            }) as i32);
        }
    }
    pub fn ease_own(&self, r: &Any, q: &Arr<f64>, kept: &Arr<f64>, most: f64) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_ease(Bones::at(r).ptr() as _, Bones::of_ds(q).ptr() as _, Bones::of_ds(kept).ptr() as _, most as _)
            }) as i32);
        }
    }
    pub fn place_own(&self, r: &Any, q: &Arr<f64>, root: &Arr<f64>, where_: &Arr<f64>, joint: &Arr<f64>, size: &Arr<f64>, had: &Arr<f64>, wq: &Arr<f64>,
        wp: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_place(Bones::at(r).ptr() as _, Bones::of_ds(q).ptr() as _, Bones::of_ds(root).ptr() as _, Bones::of_ds(where_).ptr() as _,
                    Bones::of_ds(joint).ptr() as _, Bones::of_ds(size).ptr() as _, Bones::of_ds(had).ptr() as _, Bones::of_ds(wq).ptr() as _,
                    Bones::of_ds(wp).ptr() as _)
            }) as i32);
        }
    }
    pub fn skin_own(&self, r: &Any, wq: &Arr<f64>, wp: &Arr<f64>, eye: &Arr<f64>, size: &Arr<f64>, shape: &Arr<f64>, sway: &Arr<f64>, out: &Arr<f32>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_skin(Bones::at(r).ptr() as _, Bones::of_ds(wq).ptr() as _, Bones::of_ds(wp).ptr() as _, Bones::of_ds(eye).ptr() as _,
                    Bones::of_ds(size).ptr() as _, Bones::of_ds(shape).ptr() as _, Bones::of_ds(sway).ptr() as _, Seg::of(out).ptr() as _)
            }) as i32);
        }
    }
    pub fn clip_own(&self, t: &Arr<f64>, k: &Arr<f64>) -> Any {
        Bones::kept(&Seg::at(unsafe { crate::native::hp_clip(Bones::of_ds(t).ptr() as _, Bones::of_ds(k).ptr() as _, t.len()) } as usize),
            |a| unsafe { crate::native::hp_clip_free(a as _) })
    }
    pub fn at_3_own(&self, c: &Any, x: f64, out: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe { crate::native::hp_clip_at(Bones::at(c).ptr() as _, x as _, Bones::of_ds(out).ptr() as _) }) as i32);
        }
    }
    pub fn list(a: &Arr<Any>) -> Seg {
        let l: Arr<i64> = Arr::<i64>::new(a.len());
        for i in 0..l.len() { l.set(i, if a[i].is_null() { 0 } else { Bones::at(&a[i]).address() }); }
        Seg::of(&l)
    }
    pub fn set_gaits_own(&self, clips: &Arr<Any>) -> Any {
        {
            Bones::st().STAY.add(clips.clone());
            let s: Seg = Seg::at((unsafe { crate::native::hp_gaits(Bones::list(clips).ptr() as _) }) as usize);
            return if s.address() == 0 { Any::NULL } else { Any::of(Kept::new(&s)) };
        }
    }
    pub fn style_own(&self, ready: &Arr<f64>, guard: &Arr<f64>, speed: f64, many: &Arr<i32>, clips: &Arr<Any>, numbers: &Arr<f64>) -> Any {
        {
            Bones::st().STAY.add(clips.clone());
            let s: Seg = Seg::at((unsafe {
                crate::native::hp_style(Bones::of_ds(ready).ptr() as _, Bones::of_ds(guard).ptr() as _, speed as _, Seg::of(many).ptr() as _,
                    Bones::list(clips).ptr() as _, Bones::of_ds(numbers).ptr() as _)
            }) as usize);
            return if s.address() == 0 { Any::NULL } else { Any::of(Kept::new(&s)) };
        }
    }
    pub fn or(r: &Any) -> Seg { if r.is_null() { Seg::NULL } else { Bones::at(r) } }
    pub fn fight_own(&self, gaits: &Any, style: &Any, attack: &Any, act: &Any, dodge: &Any, fighter: &Arr<f64>, flow: &Arr<f64>, out: &Arr<f64>,
        dt: f64) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_fight(Bones::at(gaits).ptr() as _, Bones::at(style).ptr() as _, Bones::or(attack).ptr() as _, Bones::or(act).ptr() as _,
                    Bones::at(dodge).ptr() as _, Bones::of_ds(fighter).ptr() as _, Bones::of_ds(flow).ptr() as _, Bones::of_ds(out).ptr() as _, dt as _)
            }) as i32);
        }
    }
    pub fn travel_own(&self, gaits: &Any, s: &Arr<f64>, stance: &Arr<f64>, out: &Arr<f64>) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_travel(Bones::at(gaits).ptr() as _, Bones::of_ds(s).ptr() as _, Bones::of_ds(stance).ptr() as _, Bones::of_ds(out).ptr() as _)
            }) as i32);
        }
    }
    pub fn soft_own(&self, r: &Any, lies: &Arr<i32>, t: f64) -> Any {
        Bones::kept(&Seg::at(unsafe { crate::native::hp_soft(Bones::at(r).ptr() as _, Seg::of(lies).ptr() as _, t) } as usize),
            |a| unsafe { crate::native::hp_soft_free(a as _) })
    }
    pub fn soft_9_own(&self, s: &Any, r: &Any, air: &Arr<f64>, fresh: bool, q: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, had: &Arr<f64>, quick: f64) -> bool {
        {
            return Bones::fine((unsafe {
                crate::native::hp_soft_update(Bones::at(s).ptr() as _, Bones::at(r).ptr() as _, Bones::of_ds(air).ptr() as _, (if fresh { 1 } else { 0 }) as _,
                    Bones::of_ds(q).ptr() as _, Bones::of_ds(wq).ptr() as _, Bones::of_ds(wp).ptr() as _, Bones::of_ds(had).ptr() as _, quick as _)
            }) as i32);
        }
    }
    pub fn flesh_own(&self, r: &Any) -> Any {
        Bones::kept(&Seg::at(unsafe { crate::native::hp_flesh(Bones::at(r).ptr() as _) } as usize), |a| unsafe { crate::native::hp_flesh_free(a as _) })
    }
    pub fn flesh_9_own(&self, s: &Any, r: &Any, how: &Arr<f64>, wq: &Arr<f64>, wp: &Arr<f64>, wide: &Arr<f64>, shape: &Arr<f64>, weight: &Arr<f64>,
        out: &Arr<f64>) -> f64 {
        {
            let d: f64 = (unsafe {
                crate::native::hp_flesh_update(Bones::at(s).ptr() as _, Bones::at(r).ptr() as _, Bones::of_ds(how).ptr() as _, Bones::of_ds(wq).ptr() as _,
                    Bones::of_ds(wp).ptr() as _, Bones::of_ds(wide).ptr() as _, Bones::of_ds(shape).ptr() as _, Bones::of_ds(weight).ptr() as _,
                    Bones::of_ds(out).ptr() as _)
            }) as f64;
            Bones::fine(if d < 0. { 0 } else { 1 });
            return d;
        }
    }
    pub fn hit_own(&self, r: &Any, wq: &Arr<f64>, wp: &Arr<f64>, line: &Arr<f64>, sweep: bool, mask: i32, out: &Arr<f64>) -> i32 {
        {
            let n: i32 = (unsafe {
                crate::native::hp_hit(Bones::at(r).ptr() as _, Bones::of_ds(wq).ptr() as _, Bones::of_ds(wp).ptr() as _, Bones::of_ds(line).ptr() as _,
                    (if sweep { 1 } else { 0 }) as _, mask as _, Bones::of_ds(out).ptr() as _)
            }) as i32;
            Bones::fine(if n < 0 { 0 } else { 1 });
            return n;
        }
    }
}

/// Lives as long as the skeleton that holds it.
#[derive(Default)]
#[repr(C)]
pub struct Kept { pub at: Seg, }
impl rt::Obj for Kept {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 147, name: "hp.Bones$Kept", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.at, to); }
}
#[allow(dead_code)]
impl Kept { pub fn new(at: &Seg) -> Ref<Kept> { Ref::new(Kept { at: at.clone() }) } }

