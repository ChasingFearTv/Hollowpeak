#[allow(unused_imports)]
use crate::prelude::*;

/// A body somebody modelled elsewhere, as the distance to its skin on a fine grid in the rest pose of the skeleton (made by tools/body.py). Both sides are the
/// same, so only one is kept.
#[derive(Default)]
#[repr(C)]
pub struct Body {
    pub nx: Var<i32>,
    pub ny: Var<i32>,
    pub nz: Var<i32>,
    pub h: Var<f64>,
    pub x0: Var<f64>,
    pub y0: Var<f64>,
    pub z0: Var<f64>,
    pub most: Var<f64>,
    pub d: Var<Arr<i8>>,
    pub size: Var<f64>,
    pub up: Var<f64>,
    /// Tells different bodies apart.
    pub sum: Var<i64>,
}
impl rt::Obj for Body {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 2, name: "engine.anim.Body", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.d, to); }
}
/// What all of `Body` share.
#[derive(Default)]
pub struct BodyStatics {
    pub ALL: Fin<Map<Str, Ref<Body>>>,
    pub NONE: Fin<Ref<Body>>,
}
static BODY_STATICS: rt::shared::Statics<BodyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Body {
    #[inline]
    pub fn st() -> &'static BodyStatics { BODY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BodyStatics) {
        Fin::init(&st.ALL, Map::new());
        Fin::init(&st.NONE, Body::new());
    }
    pub fn new() -> Ref<Body> {
        let it = Ref::<Body>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.size.set(1.); }
    pub fn new_1(a: &Arr<i8>) -> Ref<Body> {
        let it = Ref::<Body>::alloc(); it.construct_1(a); it
    }
    pub fn construct_1(&self, a: &Arr<i8>) {
        self.size.set(1.);
        let b: Buf = Buf::of(a);
        b.get_int();
        self.nx.set(b.get_int());
        self.ny.set(b.get_int());
        self.nz.set(b.get_int());
        self.h.set(b.get_float() as f64);
        self.most.set(b.get_float() as f64);
        self.x0.set(b.get_float() as f64);
        self.y0.set(b.get_float() as f64);
        self.z0.set(b.get_float() as f64);
        self.d.set(Arr::<i8>::new(self.nx.get() * self.ny.get() * self.nz.get()));
        let i: Inflater = Inflater::new();
        i.set_input(a, b.position(), b.remaining());
        let mut n: i32 = 0;
        while n < self.d.peek().len() {
            let k: i32 = i.inflate(&self.d.get(), n, self.d.peek().len() - n);
            if k <= 0 { Ex::text(ExKind::DataFormat, &s!("cut short")).throw(); }
            n += k;
        }
        ();
        let c: Crc = Crc::new();
        c.update(a);
        self.sum.set(c.get_value());
    }
    /// The body in res/bodies with this name, or null when there is none.
    pub fn of(name: &Str) -> Ref<Body> {
        let b: Ref<Body> = Body::st().ALL.compute_if_absent(name.clone(), |n: &Str| {
            let p: Path = Gpu::st().res.peek().resolve(&s!("bodies")).resolve(&cat!(n, ".bin"));
            if !Files::exists(&p) { return Body::st().NONE.clone(); }
            {
                let end = attempt(|| -> Flow<Ref<Body>> {
                    return Flow::Return(Body::new_1(&Files::read_all_bytes(&p)));
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => unreachable!(),
                    Ok(Flow::Return(v)) => { return v; }
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Exception) => {
                        Log::error(&cat!("body ", n), &e);
                        return Body::st().NONE.clone();
                    }
                    Err(e) => e.throw(),
                }
            }
        });
        if b == Body::st().NONE { Ref::NULL } else { b.clone() }
    }
    /// The same body as seen from a space in which it is k times smaller: a height y there is y * k + up here.
    pub fn in_(&self, k: f64, up: f64) -> Ref<Body> {
        let b: Ref<Body> = Body::new();
        b.nx.set(self.nx.get());
        b.ny.set(self.ny.get());
        b.nz.set(self.nz.get());
        b.h.set(self.h.get());
        b.most.set(self.most.get());
        b.x0.set(self.x0.get());
        b.y0.set(self.y0.get());
        b.z0.set(self.z0.get());
        b.d.set(self.d.get());
        b.size.set(k);
        b.up.set(up);
        b.sum.set(self.sum.get() * 31 + (k.to_bits() as i64) * 7 + (up.to_bits() as i64));
        b
    }
    /// Metres to the skin, below 0 inside; never more than a few centimetres.
    pub fn at(&self, x: f64, y: f64, z: f64) -> f64 {
        if self.size.get() == 1. && self.up.get() == 0. { self.own(x, y, z) } else {
            self.own(x * self.size.get(), y * self.size.get() + self.up.get(), z * self.size.get()) / self.size.get()
        }
    }
    pub fn own(&self, x: f64, y: f64, z: f64) -> f64 {
        let mut u: f64 = (x.abs() - self.x0.get()) / self.h.get();
        let mut v: f64 = (y - self.y0.get()) / self.h.get();
        let mut w: f64 = (z - self.z0.get()) / self.h.get();
        if u >= (self.nx.get() - 1) as f64 || v <= 0. || v >= (self.ny.get() - 1) as f64 || w <= 0.
            || w >= (self.nz.get() - 1) as f64 { return self.most.get(); }
        let i: i32 = u as i32;
        let j: i32 = v as i32;
        let k: i32 = w as i32;
        u -= i as f64;
        v -= j as f64;
        w -= k as f64;
        let o: i32 = (i * self.ny.get() + j) * self.nz.get() + k;
        let p: i32 = o + self.nz.get();
        let q: i32 = o + self.ny.get() * self.nz.get();
        let r: i32 = q + self.nz.get();
        let a: f64 = (self.d.peek()[o] as f64 * (1. - w) + self.d.peek()[o + 1] as f64 * w) * (1. - v) + (self.d.peek()[p] as f64 * (1. - w) + self.d.peek()[p
            + 1] as f64 * w) * v;
        let b: f64 = (self.d.peek()[q] as f64 * (1. - w) + self.d.peek()[q + 1] as f64 * w) * (1. - v) + (self.d.peek()[r] as f64 * (1. - w) + self.d.peek()[r
            + 1] as f64 * w) * v;
        (a * (1. - u) + b * u) / 127. * self.most.get()
    }
}

