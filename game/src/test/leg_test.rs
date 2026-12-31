#[allow(unused_imports)]
use crate::prelude::*;

/// Lets every creature that brings its own bones walk, run and strike without a window, and tells which joint jumps from one frame to the next, and when.
pub struct LegTest;
/// What all of `LegTest` share.
#[derive(Default)]
pub struct LegTestStatics {
    pub MOVES: Fin<Map<Str, Ref<motion::Clip>>>,
    pub NAMES: Fin<List<Str>>,
}
static LEG_TEST_STATICS: rt::shared::Statics<LegTestStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl LegTest {
    pub const DT: f64 = 1_f64 / 90.;
    #[inline]
    pub fn st() -> &'static LegTestStatics { LEG_TEST_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LegTestStatics) {
        Fin::init(&st.MOVES, Map::sorted());
        Fin::init(&st.NAMES, List::new());
    }
    pub fn turn(a: &Arr<f64>, b: &Arr<f64>) -> f64 {
        let mut d: f64 = 0.;
        for k in 0..4 { d += a[k] * b[k]; }
        ((2. * min(1., d.abs()).acos()) * 57.29577951308232)
    }
    pub fn body(f: &Str) {
        let a: Arr<i8> = Files::read_all_bytes(&Path::of(f));
        let mut e: i32 = 0;
        while a[e] as i32 != '\n' as u16 as i32 { e += 1; }
        let h: Map<Str, Any> = Json::map(&Json::read(&Str::bytes(&a.copy_of_range(0, 0 + e))));
        if h.get(&s!("size")).is_null() || h.get(&s!("joints")).is_null() { return; }
        let n: Str = Path::of(f).get_file_name().to_str().replace(&s!(".skin"), &s!(""));
        Models::measures(&n, &Json::map(&h.get(&s!("size"))), &Json::map(&h.get(&s!("joints"))));
        LegTest::st().NAMES.add(n.clone());
    }
    pub fn add(o: &Any) {
        let mut a: Ref<Attack> = Default::default();
        if o.bind_to(&mut a) { LegTest::st().MOVES.put_quiet(a.name.clone(), a.clip.clone()); } else {
            let mut l: Arr<Any> = Default::default();
            if o.bind_to(&mut l) {
                for q in l.iter() { LegTest::add(&q); }
            }
        }
    }
    pub fn moves() {
        for m in Files::names(&Path::of(&s!("res/moves"))).iter() {
            let n = m.replace(&s!(".bin"), &s!(""));
            LegTest::st().MOVES.put_quiet(n.clone(), Moves::of(&n));
        }
        for s in crate::engine::combat::style::Style::st().ALL.values().iter() {
            for l in [&s.light, &s.heavy, &s.sprint, &s.air] {
                for a in l.get().iter() { LegTest::st().MOVES.put_quiet(a.name.clone(), a.clip.clone()); }
            }
        }
    }
    pub fn move_(n: &Str) -> Ref<motion::Clip> {
        {
            let end = attempt(|| -> Flow<()> {
                if LegTest::st().MOVES.is_empty() { LegTest::moves(); }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
        LegTest::st().MOVES.get(n)
    }
    pub fn main(x: &Arr<Str>) {
        LegTest::moves();
        {
            let end = attempt(|| -> Flow<()> {
                let d: List<Path> = Files::list(&Path::of(&s!("art/models")));
                let end = attempt(|| -> Flow<()> {
                    for p in d.sorted().iter() {
                        if p.to_str().ends_with(&s!(".skin")) { LegTest::body(&p.to_str()); }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        let one: Str = if rt::text::setting(&s!("one")).is_null() { Str::NULL } else { rt::text::setting(&s!("one")).replace_char('_' as u16, ' ' as u16) };
        let mut bad: i32 = 0;
        let mut n: i32 = 0;
        let mut sum: f64 = 0.;
        let out: List<Str> = List::new();
        for name in LegTest::st().NAMES.iter() {
            if !one.is_null() && !one.equals(&name) { continue; }
            let j: Map<Str, Arr<f64>> = Models::joints(&name);
            let w: Ref<Watch> = Watch::new();
            let mut limit: f64 = Default::default();
            if j.contains_key(&s!("hindL")) && j.contains_key(&s!("neck")) {
                let q: Ref<Quad> = Quad::new();
                let r: Ref<Rig> = q.set_rig(&name);
                let mut p: Ref<Pose> = Pose::new(&r);
                r.halves();
                p = Pose::new(&r);
                let s: Ref<quad::State> = quad::State::new();
                let top: f64 = 7. * (q.leg.get() / 0.56).sqrt();
                for round in 0_i32..8 {
                    s.attack.set(-1.);
                    w.last.set(Arr::NULL);
                    s.kind.set(arr![0, 1, 3, 3, 2, 4, 5, 7][round]);
                    s.paw.set(if round == 3 { -1 } else { 1 });
                    {
                        let mut t: f64 = 0.;
                        while t < 2.6 {
                            s.speed.set(if round % 2 == 0 { min(top, t * 3.) } else { 0.8 });
                            s.attack.set(if t > 1.5 && t < 2.45 { t - 1.5 } else { -1. });
                            s.turn.set(t.sin());
                            for i in 0..4 { s.lift.set(i, 0.12 * (t * 2. + i as f64).sin()); }
                            q.pose(&p, &s, LegTest::DT);
                            w.see(&p, &say!(&s!("kind %d v %.1f a %.2f"), s.kind.get(), s.speed.get(), s.attack.get()));
                            if !one.is_null() && !w.at.peek().is_empty() && w.most.get() > 30. {
                                let z: Text = Text::new();
                                let bn: Str = w.at.peek().split(&s!(" "))[0].replace(&s!("half:"), &s!(""));
                                let b: i32 = r.id(&bn);
                                let g: Arr<f64> = w.last.peek()[b].clone();
                                let u: Arr<f64> = w.last.get()[r.bones.at(b).parent.get()].clone();
                                z.append(&say!(&s!(" turn %.0f about %.1f %.1f %.1f"), ((2. * min(1., g[3].abs()).acos()) * 57.29577951308232), g[0], g[1],
                                    g[2]));
                                let hip: i32 = r.id(&cat!(bn.substring_to(0, 4), bn.substring(bn.len() - 1)));
                                let ft: i32 = r.id(&cat!(bn.substring_to(0, 4), "ft", bn.substring(bn.len() - 1)));
                                let lo: i32 = r.id(&cat!(bn.substring_to(0, 4), "lo", bn.substring(bn.len() - 1)));
                                let l1: f64 = hypot(r.bones.at(hip).y.get() - r.bones.at(lo).y.get(), r.bones.at(hip).z.get() - r.bones.at(lo).z.get());
                                let l2: f64 = hypot(r.bones.at(ft).y.get() - r.bones.at(lo).y.get(), r.bones.at(ft).z.get() - r.bones.at(lo).z.get());
                                z.append(&say!(&s!("  hip to foot %.2f %.2f %.2f of legs %.2f + %.2f"), p.wp[ft][0] - p.wp[hip][0], p.wp[ft][1] - p.wp[hip][1],
                                    p.wp[ft][2] - p.wp[hip][2], l1, l2));
                                println!("{}", &cat!("  ", w.at.get(), " ", rt::names::round(w.most.get()), z));
                                w.most.set(0.);
                            }
                            t += LegTest::DT;
                        }
                    }
                }
                limit = 45.;
            } else if j.contains_key(&s!("leg0L")) {
                let c: Ref<Crawler> = Crawler::new();
                c.pairs.set(0);
                while j.contains_key(&cat!("leg", c.pairs.get(), "L")) { c.pairs.add(1); }
                let r: Ref<Rig> = c.set_rig(&name);
                r.halves();
                let p: Ref<Pose> = Pose::new(&r);
                for round in 0..4 {
                    let s: Ref<crawler::State> = crawler::State::new();
                    w.last.set(Arr::NULL);
                    s.kind.set(round & 1);
                    {
                        let mut t: f64 = 0.;
                        while t < 3. {
                            s.speed.set(min(if round > 1 { 0.7 } else { 4. }, t * 3.));
                            s.attack.set(if t > 1.7 { t - 1.7 } else { -1. });
                            s.turn.set(t.sin());
                            c.pose(&p, &s, LegTest::DT);
                            w.see(&p, &say!(&s!("kind %d v %.1f a %.2f"), s.kind.get(), s.speed.get(), s.attack.get()));
                            if !one.is_null() && w.most.get() > 30. {
                                println!("{}", &cat!("  ", w.at.get(), " ", rt::names::round(w.most.get())));
                                w.most.set(0.);
                            }
                            t += LegTest::DT;
                        }
                    }
                }
                limit = 45.;
            } else if Models::size(&name).contains_key(&s!("torso")) {
                let b: Ref<Biped> = Biped::new();
                if !Models::measure(&name, &b) { continue; }
                let r: Ref<Rig> = b.rig();
                r.halves();
                let p: Ref<Pose> = Pose::new(&r);
                for e in LegTest::st().MOVES.entries().iter() {
                    let c: Ref<motion::Clip> = e.get_value();
                    let ch: Arr<f64> = Arr::<f64>::new(Motion::N);
                    let last: Arr<f64> = Arr::NULL;
                    w.last.set(Arr::NULL);
                    {
                        let mut t: f64 = 0.;
                        while t < c.length.get() {
                            c.at(t, &ch);
                            Motion::solve(&p, &ch, 0.3, &Arr::NULL, &Arr::NULL);
                            w.see(&p, &cat!(e.get_key(), say!(&s!(" %.2f"), t)));
                            if !one.is_null() && w.most.get() > 30. {
                                print!("{}", say!(&s!("  %s %.0f: r %.2f %.2f %.2f l %.2f %.2f %.2f open %.1f %.1f B %.2f %.2f %.2f lon %.1f tuck %.1f%n"),
                                    w.at.get(), w.most.get(), ch[Motion::RX], ch[Motion::RY], ch[Motion::RZ], ch[Motion::LX], ch[Motion::LY], ch[Motion::LZ],
                                    ch[Motion::GR], ch[Motion::GL], ch[Motion::BX], ch[Motion::BY], ch[Motion::BZ], ch[Motion::LON], ch[Motion::TUCK]));
                                w.most.set(0.);
                            }
                            t += LegTest::DT;
                        }
                    }
                }
                limit = 45.;
            } else { continue; }
            n += 1;
            if w.most.get() > limit { bad += 1; }
            sum += w.most.get();
            out.add(say!(&s!("%5.0f  %-20s %s"), w.most.get(), name, w.at.get()));
        }
        out.sort(|a, b| rt::Key::order(b, a));
        {
            let mut i: i32 = 0;
            while i < min(out.size(), rt::text::setting_int(&s!("show"), 40)) {
                println!("{}", &out.get(i));
                i += 1;
            }
        }
        println!("{}", &cat!(bad, " of ", n, " creatures jump, mean ", rt::names::round(sum / n as f64)));
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Watch {
    pub last: Var<Arr<Arr<f64>>>,
    pub most: Var<f64>,
    pub at: Var<Str>,
    pub by: Fin<Map<Str, f64>>,
}
impl rt::Obj for Watch {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 462, name: "engine.anim.LegTest$Watch", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.last, to);
        rt::cycles::see(&self.by, to);
    }
}
#[allow(dead_code)]
impl Watch {
    pub fn new() -> Ref<Watch> {
        let it = Ref::<Watch>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.at.set(s!(""));
        Fin::init(&self.by, Map::sorted());
    }
    pub fn see(&self, p: &Ref<Pose>, when: &Str) {
        if !rt::text::setting_is(&s!("raw")) { p.ease(LegTest::DT); }
        p.solve(0., 0., 0., &Q::id(), 1.);
        let now: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(p.q.len());
        for i in 0..now.len() {
            let b: Ref<rig::Bone> = p.rig.get(i);
            if b.soft.get() || b.hang.get() > 0. {
                now.set(i, Q::id());
                continue;
            }
            now.set(i, if b.parent.get() < 0 { Q::id() } else { Q::mul(&Q::inv(&p.wq[b.parent.get()]), &p.wq[i]) });
            if !self.last.peek().is_null() {
                let t: f64 = LegTest::turn(&now[i], &self.last.peek()[i]);
                self.by.merge(b.name.clone(), t, |&a0: &f64, &a1: &f64| max(a0, a1));
                if t > self.most.get() {
                    self.most.set(t);
                    self.at.set(cat!(b.name, " ", when));
                }
            }
        }
        self.last.set(now.clone());
    }
}

