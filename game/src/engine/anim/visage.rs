#[allow(unused_imports)]
use crate::prelude::*;

/// A living head somebody modelled elsewhere: its own mesh with free eyelids and lips, eyeballs, lashes, teeth and tongue (made by tools/face.py, moved and
/// painted by res/shaders/visage.glsl).
/// It stands where the head of the hero is.
#[derive(Default)]
#[repr(C)]
pub struct Visage {
    /// The full pieces, then those for people far away.
    pub level: Fin<Arr<Arr<Ref<Piece>>>>,
    /// The room it fills.
    pub solid: Fin<Ref<crate::engine::anim::body::Body>>,
    pub sum: Var<i64>,
}
impl rt::Obj for Visage {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 62, name: "engine.anim.Visage", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.level, to);
        rt::cycles::see(&self.solid, to);
    }
}
/// What all of `Visage` share.
#[derive(Default)]
pub struct VisageStatics { pub ALL: Fin<Map<Str, Ref<Visage>>>, }
static VISAGE_STATICS: rt::shared::Statics<VisageStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Visage {
    /// What a piece is.
    pub const SKIN: i32 = 0;
    pub const EYE: i32 = 1;
    pub const LASH: i32 = 2;
    pub const MOUTH: i32 = 3;
    /// Numbers of one corner: place, normal, way of the upper lid, of the lower one, share of the jaw, red of the lips, way forward over the eyeball, and
    /// three more that depend on the piece.
    pub const N: i32 = 14;
    #[inline]
    pub fn st() -> &'static VisageStatics { VISAGE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static VisageStatics) { Fin::init(&st.ALL, Map::new()); }
    pub fn new(n: &Str) -> Ref<Visage> {
        let it = Ref::<Visage>::alloc(); it.construct(n); it
    }
    pub fn construct(&self, n: &Str) {
        Fin::init(&self.level, Arr::<Arr<Ref<Piece>>>::new(2));
        let a: Arr<i8> = Files::read_all_bytes(&Gpu::st().res.peek().resolve(&s!("bodies")).resolve(&cat!(n, ".mesh")));
        Fin::init(&self.solid, crate::engine::anim::body::Body::of(n));
        let c: Crc = Crc::new();
        c.update(&a);
        self.sum.set(c.get_value());
        let h: Buf = Buf::of(&a);
        let d: Arr<i8> = Arr::<i8>::new(h.get_int());
        let i: Inflater = Inflater::new();
        i.set_input(&a, 4, a.len() - 4);
        let mut at: i32 = 0;
        while at < d.len() {
            let k: i32 = i.inflate(&d, at, d.len() - at);
            if k <= 0 { Ex::text(ExKind::DataFormat, &s!("cut short")).throw(); }
            at += k;
        }
        ();
        let b: Buf = Buf::of(&d);
        for l in 0..2 {
            self.level.set(l, Arr::<Ref<Piece>>::new(b.get_int()));
            for k in 0..self.level[l].len() {
                let p: Ref<Piece> = self.level[l].clone().put(k, Piece::new());
                p.kind.set(b.get_int());
                p.v.set(Arr::<f32>::new(b.get_int() * Visage::N));
                p.t.set(Arr::<i32>::new(b.get_int() * 3));
                Floats::of(&b).read(&p.v.get());
                b.set_position(b.position() + p.v.peek().len() * 4);
                Ints::of(&b).read(&p.t.get());
                b.set_position(b.position() + p.t.peek().len() * 4);
            }
        }
    }
    /// The head in res/bodies with this name.
    pub fn of(name: &Str) -> Ref<Visage> {
        Visage::st().ALL.compute_if_absent(name.clone(), |n: &Str| {
            {
                let end = attempt(|| -> Flow<Ref<Visage>> {
                    return Flow::Return(Visage::new(n));
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => unreachable!(),
                    Ok(Flow::Return(v)) => { return v; }
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Exception) => {
                        Log::error(&cat!("head ", n), &e);
                        Ex::caused(ExKind::IllegalState, &e).throw();
                    }
                    Err(e) => e.throw(),
                }
            }
        })
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Piece {
    pub kind: Var<i32>,
    pub v: Var<Arr<f32>>,
    pub t: Var<Arr<i32>>,
}
impl rt::Obj for Piece {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 63, name: "engine.anim.Visage$Piece", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.t, to);
    }
}
#[allow(dead_code)]
impl Piece {
    pub fn new() -> Ref<Piece> {
        let it = Ref::<Piece>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

