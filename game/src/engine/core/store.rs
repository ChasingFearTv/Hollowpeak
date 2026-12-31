#[allow(unused_imports)]
use crate::prelude::*;

/// Keeps things on disk that take long to work out and always come out the same: painted textures, for example.
/// Every entry remembers which code made it. When that code changes, the entry is made anew by itself.
pub struct Store;
/// What all of `Store` share.
#[derive(Default)]
pub struct StoreStatics {
    /// Finished work that came with the game (-Dengine.made), never written to.
    pub SHIPPED: Fin<Path>,
    pub shipped: Fin<Count<i64>>,
    pub reused: Fin<Count<i64>>,
    pub rebuilt: Fin<Count<i64>>,
    pub dir: Vol<Path>,
}
static STORE_STATICS: rt::shared::Statics<StoreStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Store {
    #[inline]
    pub fn st() -> &'static StoreStatics { STORE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static StoreStatics) {
        Fin::init(&st.SHIPPED, if rt::text::setting(&s!("engine.made")).is_null() { Path::NULL } else { Path::of(&rt::text::setting(&s!("engine.made"))) });
        Fin::init(&st.shipped, Count::<i64>::new(0));
        Fin::init(&st.reused, Count::<i64>::new(0));
        Fin::init(&st.rebuilt, Count::<i64>::new(0));
    }
    pub fn report() -> Str {
        cat!("Asset cache: bundled=", Store::st().shipped.get(), " local=", Store::st().reused.get(), " generated=", Store::st().rebuilt.get())
    }
    /// Where to keep things. Until this is called nothing is kept, and everything is worked out each time.
    pub fn in_(d: &Path) {
        {
            let end = attempt(|| -> Flow<()> {
                Files::create_directories(d);
                Store::st().dir.set(d.clone());
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => {
                    Log::error(&s!("no place to keep finished work"), &e);
                    Store::st().dir.set(Path::NULL);
                }
                Err(e) => e.throw(),
            }
        }
    }
    /// The folder for finished work, null when nothing is kept.
    pub fn dir() -> Path { Store::st().dir.get() }
    /// A number for the code of these classes, with everything that is written inside them.
    pub fn code(cs: &Arr<Str>) -> i64 {
        cs.iter().fold(0i64, |h, c| {
            let v = crate::hand::code_of(c.as_str()); if v == 0 { rt::fail(ExKind::IllegalArgument,
                &format!("no source {c}")) } (h.rotate_left(5) ^ v) & 0xffffffff
        }) | 1 << 40
    }
    /// The parts called this from last time, or newly made and kept for next time. Code 0 means: never keep.
    pub fn get(name: &Str, code: i64, make: &Fun<dyn Fn() -> Arr<Arr<i8>>>) -> Arr<Arr<i8>> {
        let d: Path = Store::st().dir.get();
        let f: Path = if d.is_null() || code == 0 { Path::NULL } else { d.resolve(&cat!(name, ".bin")) };
        for q in arr![if Store::st().SHIPPED.is_null() || code == 0 { Path::NULL } else { Store::st().SHIPPED.resolve(&cat!(name, ".bin")) },
            f.clone()].iter() {
            if !q.is_null() && Files::exists(&q) {
                {
                    let end = attempt(|| -> Flow<Arr<Arr<i8>>> {
                        let in_: Input = Input::open(&q);
                        let end = attempt(|| -> Flow<Arr<Arr<i8>>> {
                            let r: Arr<Arr<i8>> = Store::read(&in_, code);
                            if !r.is_null() {
                                (if q == f { Store::st().reused.clone() } else { Store::st().shipped.clone() }).step(1);
                                return Flow::Return(r.clone());
                            }
                            #[allow(unreachable_code)] Flow::On
                        });
                        in_.close();
                        match end {
                            Ok(Flow::On) => {}
                            Ok(Flow::Return(v)) => { return Flow::Return(v); }
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) => e.throw(),
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        Ok(Flow::Return(v)) => { return v; }
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) if e.is(Catch::Io) || e.is(Catch::Runtime) => { Log::info(&cat!("not usable: ", name, " (", e, ")")); }
                        Err(e) => e.throw(),
                    }
                }
            }
        }
        Store::st().rebuilt.step(1);
        let r: Arr<Arr<i8>> = (make)();
        if f.is_null() { return r; }
        {
            let end = attempt(|| -> Flow<()> {
                let t: Path = Files::create_temp_file(&d, name, &s!(".tmp"));
                {
                    let end = attempt(|| -> Flow<()> {
                        let out: Output = Output::create(&t);
                        let end = attempt(|| -> Flow<()> {
                            Store::write(&out, code, &r);
                            #[allow(unreachable_code)] Flow::On
                        });
                        out.close();
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
                {
                    let end = attempt(|| -> Flow<()> {
                        Files::replace(&t, &f);
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) if e.is(Catch::Io) => {
                            Files::delete_if_exists(&t);
                            // another window has it open: it is the same thing
                        }
                        Err(e) => e.throw(),
                    }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::info(&cat!("could not keep ", name, " (", e, ")")); }
                Err(e) => e.throw(),
            }
        }
        r
    }
    pub fn read(in_: &Input, code: i64) -> Arr<Arr<i8>> {
        if in_.read_int() != 0x53544f31 || in_.read_long() != code { return Arr::NULL; }
        let n: i32 = in_.read_int();
        if n < 0 || n > 100000 { return Arr::NULL; }
        let r: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(n);
        let c: Crc = Crc::new();
        for i in 0..n {
            let l: i32 = in_.read_int();
            if l < 0 { continue; }
            if l > 256 * 1024 * 1024 { return Arr::NULL; }
            r.set(i, Arr::<i8>::new(l));
            in_.read_fully(&r[i].clone());
            c.update(&r[i].clone());
        }
        if in_.read_long() == c.get_value() { r.clone() } else { Arr::NULL }
    }
    pub fn write(out: &Output, code: i64, r: &Arr<Arr<i8>>) {
        out.write_int(0x53544f31);
        out.write_long(code);
        out.write_int(r.len());
        let c: Crc = Crc::new();
        for b in r.iter() {
            if b.is_null() {
                out.write_int(-1);
                continue;
            }
            out.write_int(b.len());
            out.write(&b);
            c.update(&b);
        }
        out.write_long(c.get_value());
    }
}

