#[allow(unused_imports)]
use crate::prelude::*;

/// Recorded movement: clips of res/moves, made by tools/moves.py from animated skeletons. They write the same channels as everything else, so they blend with
/// it and fit every body.
pub struct Moves;
/// What all of `Moves` share.
#[derive(Default)]
pub struct MovesStatics { pub ALL: Fin<Map<Str, Ref<motion::Clip>>>, }
static MOVES_STATICS: rt::shared::Statics<MovesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Moves {
    #[inline]
    pub fn st() -> &'static MovesStatics { MOVES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MovesStatics) { Fin::init(&st.ALL, Map::new()); }
    /// The clip with this name; look() may ask for one that is not there and gets null.
    pub fn of(name: &Str) -> Ref<motion::Clip> {
        let c: Ref<motion::Clip> = Moves::look(name);
        if c.is_null() { Ex::text(ExKind::IllegalArgument, &cat!("no movement ", name)).throw(); }
        c
    }
    pub fn look(name: &Str) -> Ref<motion::Clip> {
        let mut c: Ref<motion::Clip> = Moves::st().ALL.get(name);
        if !c.is_null() { return c; }
        let f: Path = Gpu::st().res.peek().resolve(&s!("moves")).resolve(&cat!(name, ".bin"));
        if !Files::exists(&f) { return Ref::NULL; }
        {
            let end = attempt(|| -> Flow<()> {
                let b: Buf = Buf::of(&Files::read_all_bytes(&f));
                // Git LFS pointers begin with "vers", which looks like nearly two billion frames.
                let n: i32 = if b.remaining() >= 8 { b.get_int() } else { 0 };
                let fps: i32 = if n > 0 { b.get_int() } else { 0 };
                if n <= 0 || fps <= 0 || b.remaining() as i64 != n as i64 * Motion::N as i64 * 4 {
                    Ex::text(ExKind::IllegalArgument, &cat!("Missing or damaged animation ", f,
                        ". Extract the complete game ZIP again. Source builds should run git lfs pull.")).throw();
                }
                let t: Arr<f64> = Arr::<f64>::new(n);
                let k: Arr<Arr<f64>> = grid![f64; n, Motion::N];
                for i in 0..n {
                    t.set(i, i as f64 / fps as f64);
                    for j in 0..Motion::N { k[i].clone().set(j, b.get_float() as f64); }
                }
                c = motion::Clip::new_2(&t, &k);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::caused(ExKind::UncheckedIo, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
        Moves::st().ALL.put_quiet(name.clone(), c.clone());
        c
    }
}

