#[allow(unused_imports)]
use crate::prelude::*;

/// Solid things made from pictures (see tools/art): their shapes come from gear.bin, their surfaces from the picture sheets next to it. Everything lies along
/// +z with the hand at the origin; what was left in the picture faces -y, its front +x.
pub struct Relief;
/// What all of `Relief` share.
#[derive(Default)]
pub struct ReliefStatics {
    pub PANELS: Fin<Map<Str, Ref<Panel>>>,
    pub ALL: Fin<Map<Str, Ref<Piece>>>,
    pub dir: Var<Path>,
    pub sheets: Var<i32>,
    pub pictures: Var<List<Task<Buf>>>,
    pub lock_: Monitor,
}
static RELIEF_STATICS: rt::shared::Statics<ReliefStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Relief {
    #[inline]
    pub fn st() -> &'static ReliefStatics { RELIEF_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ReliefStatics) {
        Fin::init(&st.PANELS, Map::new());
        Fin::init(&st.ALL, Map::new());
    }
    pub fn panel(name: &Str) -> Ref<Panel> { Relief::st().PANELS.get(name) }
    /// Reads the shapes and starts reading the pictures; upload() then waits for them.
    pub fn load(d: &Path) {
        let _in = Relief::st().lock_.enter();
        if !Relief::st().dir.peek().is_null() { return; }
        Relief::st().dir.set(d.clone());
        let f: Path = d.resolve(&s!("gear.bin"));
        if !Files::exists(&f) { return; }
        {
            let end = attempt(|| -> Flow<()> {
                let b: Buf = Buf::of(&Files::read_all_bytes(&f)).little();
                Relief::st().sheets.set(b.get_int());
                let n: i32 = b.get_int();
                for i in 0..n {
                    let p: Ref<Piece> = Piece::new();
                    let s: Arr<i8> = Arr::<i8>::new(b.get_int());
                    b.get_bytes(&s);
                    p.name.set(Str::bytes(&s));
                    p.sheet.set(b.get_int());
                    p.corners.set(b.get_int());
                    let t: i32 = b.get_int();
                    p.head.set(b.get_float());
                    p.haft.set(b.get_float());
                    p.gem_z.set(b.get_float());
                    p.gem_x.set(b.get_float());
                    p.v.set(Arr::<f32>::new(p.corners.get() * 8));
                    Floats::of(&b).read(&p.v.get());
                    b.set_position(b.position() + p.v.peek().len() * 4);
                    p.zone.set(Arr::<i8>::new(p.corners.get()));
                    b.get_bytes(&p.zone.get());
                    p.tri.set(Arr::<i32>::new(t));
                    Ints::of(&b).read(&p.tri.get());
                    b.set_position(b.position() + t * 4);
                    {
                        let mut k: i32 = 0;
                        while k < p.v.peek().len() {
                            if k % 8 < 3 {
                                p.min.set(k % 8, rt::names::min(p.min[k % 8], p.v.peek()[k]));
                                p.max.set(k % 8, rt::names::max(p.max[k % 8], p.v.peek()[k]));
                            }
                            k += 1;
                        }
                    }
                    Relief::st().ALL.put_quiet(p.name.get(), p.clone());
                }
                let l: Path = d.resolve(&s!("suit.txt"));
                if Files::exists(&l) {
                    for s in Files::read_all_lines(&l).iter() {
                        let q: Arr<Str> = s.trim().split(&s!(" "));
                        if q.len() < 8 { continue; }
                        let p: Ref<Panel> = Panel::new(&q[0], q[1].char_at(0), parse_int(&q[2].clone()), parse_double(&q[3].clone()),
                            parse_double(&q[4].clone()), parse_double(&q[5].clone()), parse_double(&q[6].clone()), parse_float(&q[7].clone()));
                        Relief::st().PANELS.put_quiet(q[0].clone(), p.clone());
                        Relief::st().sheets.set(rt::names::max(Relief::st().sheets.get(), p.sheet + 1));
                    }
                }
                Relief::st().pictures.set(List::new());
                {
                    let mut i: i32 = 0;
                    while i < Relief::st().sheets.get() * 2 {
                        let q: Path = d.resolve(&cat!("gear", i / 2, if i % 2 == 0 { s!("") } else { s!("m") }, ".png"));
                        let t: Task<Buf> = Task::of({
                            let q = q.clone();
                            fun!(move || Gpu::picture(&q))
                        });
                        rt::threads::begin(&t);
                        Relief::st().pictures.peek().add(t.clone());
                        i += 1;
                    }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => {
                    Log::error(&s!("gear.bin"), &e);
                    Relief::st().ALL.clear();
                    Relief::st().sheets.set(0);
                }
                Err(e) => e.throw(),
            }
        }
    }
    /// Hands the sheets over to the graphics card.
    pub fn upload(r: &Ref<Renderer>) {
        if Relief::st().pictures.peek().is_null() { return; }
        {
            let end = attempt(|| -> Flow<()> {
                let more: List<Buf> = Models::load(&Pictures::st().dir.peek().resolve(&s!("models")), Relief::st().sheets.get());
                for b in Avatar::load(&Pictures::st().dir.peek().resolve(&s!("player_character")).resolve(&s!("export")),
                    Relief::st().sheets.get() + more.size() / 2).iter() { more.add(b); }
                let b: Arr<Buf> = Arr::<Buf>::new(Relief::st().sheets.get() * 2 + more.size());
                for i in 0..b.len() {
                    b.set(i, if i < Relief::st().sheets.get() * 2 { Relief::st().pictures.peek().at(i).get() } else { more.get(i - Relief::st().sheets.get() * 2) });
                }
                r.sheets(&b, b.len() / 2, Relief::st().sheets.get());
                Relief::st().pictures.set(List::NULL);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => {
                    Log::error(&s!("gear pictures"), &e);
                    Relief::st().ALL.clear();
                }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn get(name: &Str) -> Ref<Piece> { Relief::st().ALL.get(name) }
    pub fn names() -> Set<Str> { Set::copy(&Relief::st().ALL.keys()) }
    /// A mesh of the piece, with whatever the shape s holds added to it (may be null); head parts take the first tint of a draw, hafts the second, white
    /// leaves the picture as it is.
    pub fn mesh(p: &Ref<Piece>, s: &Ref<Shape>, w: &Fun<dyn Fn(&Arr<f64>)>) -> Ref<bodies::Mesh> {
        let a: Arr<i32> = Arr::<i32>::new(p.corners.get() * 9);
        let q: Arr<f64> = Arr::<f64>::new(6);
        {
            let mut i: i32 = 0;
            while i < p.corners.get() {
                let o: i32 = i * 9;
                let f: i32 = i * 8;
                for k in 0..6 { q.set(k, p.v.peek()[f + k] as f64); }
                if !w.is_null() { (w)(&q); }
                for k in 0..3 { a.set(o + k, ((q[k] as f32).to_bits() as i32)); }
                a.set(o + 3, Sculpt::oct(q[3], q[4], q[5]));
                let z: i32 = p.zone.peek()[i] as i32;
                a.set(o + 4, 0xffffff | (if z & 2 != 0 { 255_i32 << 24 } else { 0 }));
                a.set(o + 6, 255);
                a.set(o + 7, Sculpt::PAINTED << 16 | p.sheet.get() << 24 | (if z & 1 != 0 { 1 } else { 2 }) << 10);
                a.set(o + 8, round_f(p.v.peek()[f + 6] * 16384.) & 0xffff | (round_f(p.v.peek()[f + 7] * 16384.) & 0xffff) << 16);
                i += 1;
            }
        }
        let m: Ref<bodies::Mesh> = bodies::Mesh::new(&a, &p.tri.peek().copy(), 1);
        if s.is_null() { m.clone() } else { Relief::join(&m, &s.build()) }
    }
    /// Two one-bone meshes as one.
    pub fn join(a: &Ref<bodies::Mesh>, b: &Ref<bodies::Mesh>) -> Ref<bodies::Mesh> {
        let n: i32 = a.v.peek().len() / 9;
        let v: Arr<i32> = a.v.get().copy_of(a.v.peek().len() + b.v.peek().len());
        let i: Arr<i32> = a.i.get().copy_of(a.i.peek().len() + b.i.peek().len());
        b.v.get().copy_to(0, &v, a.v.peek().len(), b.v.peek().len());
        {
            let mut k: i32 = 0;
            while k < b.i.peek().len() {
                i.set(a.i.peek().len() + k, b.i.peek()[k] + n);
                k += 1;
            }
        }
        bodies::Mesh::new(&v, &i, 1)
    }
}

/// One thing. v: eight numbers per corner (x, y, z, its normal, place in the sheet); zone: 1 head, 0 haft, +2 the hollow back of a shield.
#[derive(Default)]
#[repr(C)]
pub struct Piece {
    pub name: Var<Str>,
    pub sheet: Var<i32>,
    pub corners: Var<i32>,
    pub v: Var<Arr<f32>>,
    pub zone: Var<Arr<i8>>,
    pub tri: Var<Arr<i32>>,
    pub min: Fin<Arr<f32>>,
    pub max: Fin<Arr<f32>>,
    /// Mean brightness of head and haft where they take another colour.
    pub head: Var<f32>,
    pub haft: Var<f32>,
    /// Where a jewel fits: along the thing and how far out.
    pub gem_z: Var<f32>,
    pub gem_x: Var<f32>,
}
impl rt::Obj for Piece {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 42, name: "engine.anim.Relief$Piece", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.zone, to);
        rt::cycles::see(&self.tri, to);
        rt::cycles::see(&self.min, to);
        rt::cycles::see(&self.max, to);
    }
}
#[allow(dead_code)]
impl Piece {
    pub fn new() -> Ref<Piece> {
        let it = Ref::<Piece>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.min, arr![9., 9., 9.]);
        Fin::init(&self.max, arr![-9., -9., -9.]);
    }
}

/// A flat picture to bend around a body (tools/art/suit.py): its sheet and place there. kind: F the whole width, R or L from the middle to the side, O from
/// the front edge to the outside, D round. mean is its brightness.
#[derive(Default)]
#[repr(C)]
pub struct Panel {
    pub name: Str,
    pub kind: u16,
    pub sheet: i32,
    pub u: f64,
    pub v: f64,
    pub w: f64,
    pub h: f64,
    pub mean: f32,
}
impl rt::Obj for Panel {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 43, name: "engine.anim.Relief$Panel", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.kind, &o.kind) && rt::Key::same(&self.sheet, &o.sheet) && rt::Key::same(&self.u, &o.u)
            && rt::Key::same(&self.v, &o.v) && rt::Key::same(&self.w, &o.w) && rt::Key::same(&self.h, &o.h) && rt::Key::same(&self.mean, &o.mean))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)),
            rt::Key::hash(&self.kind)), rt::Key::hash(&self.sheet)), rt::Key::hash(&self.u)), rt::Key::hash(&self.v)), rt::Key::hash(&self.w)),
            rt::Key::hash(&self.h)), rt::Key::hash(&self.mean)))
    }
}
#[allow(dead_code)]
impl Panel {
    pub fn new(name: &Str, kind: u16, sheet: i32, u: f64, v: f64, w: f64, h: f64, mean: f32) -> Ref<Panel> { Ref::new(Panel { name: name.clone(), kind, sheet,
        u, v, w, h, mean }) }
}

/// How a mesh may be bent on its way: the first three numbers are the place.
pub type Warp = dyn Fn(&Arr<f64>);

