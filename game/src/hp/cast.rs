#[allow(unused_imports)]
use crate::prelude::*;

/// Every character and creature model in the game. Models are sculpted at start-up on background threads.
#[derive(Default)]
#[repr(C)]
pub struct Cast {
    pub all: Fin<Map<Str, Ref<Model>>>,
    pub face_rects: Fin<Arr<f32>>,
    pub later: Fin<Ref<Jobs>>,
    pub asked: Fin<Set<Str>>,
}
impl rt::Obj for Cast {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 154, name: "hp.Cast", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.all, to);
        rt::cycles::see(&self.face_rects, to);
        rt::cycles::see(&self.later, to);
        rt::cycles::see(&self.asked, to);
    }
}
/// What all of `Cast` share.
#[derive(Default)]
pub struct CastStatics {
    /// What else a creature's model may be called.
    pub ALSO: Fin<Map<Str, Str>>,
    pub HERO: Fin<Ref<Biped>>,
    pub FOLK: Fin<Ref<Biped>>,
    pub IMP: Fin<Ref<Biped>>,
    pub BONES: Fin<Ref<Biped>>,
    pub GOLEM: Fin<Ref<Biped>>,
}
static CAST_STATICS: rt::shared::Statics<CastStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Cast {
    #[inline]
    pub fn st() -> &'static CastStatics { CAST_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static CastStatics) {
        Fin::init(&st.ALSO, Map::of([(s!("hen"), s!("chicken")), (s!("gator"), s!("alligator")), (s!("boneling"), s!("skeleton")), (s!("glob"), s!("slime")),
            (s!("weaver"), s!("spider")), (s!("wraith"), s!("ghost")), (s!("bull"), s!("minotaur")), (s!("gruk"), s!("goblin")), (s!("cat"),
            s!("mountain cat"))]));
        Fin::init(&st.HERO, Biped::new());
        Fin::init(&st.FOLK, Biped::new());
        Fin::init(&st.IMP, Biped::new());
        Fin::init(&st.BONES, Biped::new());
        Fin::init(&st.GOLEM, Biped::new());
        {
            Cast::st().FOLK.leg.set(0.60);
            Cast::st().FOLK.torso.set(0.47);
            Cast::st().FOLK.shoulder.set(0.165);
            Cast::st().FOLK.arm.set(0.46);
            Cast::st().FOLK.neck.set(0.06);
            Cast::st().FOLK.head.set(0.30);
            Cast::st().FOLK.hip_w.set(0.09);
            Cast::st().FOLK.foot.set(0.15);
            Cast::st().FOLK.hand.set(1.02);
            Cast::st().IMP.hand.set(1.28);
            Cast::st().BONES.hand.set(0.96);
            Cast::st().GOLEM.hand.set(2.6);
            Cast::st().GOLEM.fingers.set(false);
            Cast::st().FOLK.cape.set(true);
            Cast::st().FOLK.tail.set(true);
            Cast::st().IMP.leg.set(0.46);
            Cast::st().IMP.torso.set(0.40);
            Cast::st().IMP.shoulder.set(0.165);
            Cast::st().IMP.arm.set(0.56);
            Cast::st().IMP.neck.set(0.05);
            Cast::st().IMP.head.set(0.28);
            Cast::st().IMP.hip_w.set(0.085);
            Cast::st().IMP.foot.set(0.17);
            Cast::st().IMP.cape.set(Cast::st().IMP.tail.put(false));
            Cast::st().BONES.leg.set(0.84);
            Cast::st().BONES.torso.set(0.46);
            Cast::st().BONES.shoulder.set(0.165);
            Cast::st().BONES.arm.set(0.54);
            Cast::st().BONES.neck.set(0.09);
            Cast::st().BONES.head.set(0.24);
            Cast::st().BONES.cape.set(true);
            Cast::st().BONES.tail.set(false);
            Cast::st().GOLEM.leg.set(0.92);
            Cast::st().GOLEM.torso.set(1.05);
            Cast::st().GOLEM.shoulder.set(0.56);
            Cast::st().GOLEM.arm.set(1.35);
            Cast::st().GOLEM.neck.set(0.10);
            Cast::st().GOLEM.head.set(0.42);
            Cast::st().GOLEM.hip_w.set(0.26);
            Cast::st().GOLEM.foot.set(0.30);
            Cast::st().GOLEM.cape.set(Cast::st().GOLEM.tail.put(false));
            Cast::st().HERO.flesh(0.130, 0.086, 0.076, 0.114, 0.085, 0.070, 0.050, 0.043, 0.037);
            Cast::st().FOLK.flesh(0.150, 0.114, 0.127, 0.152, 0.124, 0.098, 0.064, 0.056, 0.050);
            Cast::st().IMP.flesh(0.152, 0.114, 0.146, 0.136, 0.114, 0.084, 0.056, 0.056, 0.047);
        }
    }
    pub fn new(jobs: &Ref<Jobs>) -> Ref<Cast> {
        let it = Ref::<Cast>::alloc(); it.construct(jobs); it
    }
    pub fn construct(&self, jobs: &Ref<Jobs>) {
        Fin::init(&self.all, Map::new());
        Fin::init(&self.face_rects, Arr::<f32>::new(64));
        Fin::init(&self.asked, Set::new());
        Fin::init(&self.later, jobs.clone());
        for b in arr![arr![Any::of(s!("gruk")), Any::of(Cast::st().IMP.clone())], arr![Any::of(s!("boneling")), Any::of(Cast::st().BONES.clone())],
            arr![Any::of(s!("golem")), Any::of(Cast::st().GOLEM.clone())], arr![Any::of(s!("ogre")), Any::of(Beasts::st().OGRE.clone())],
            arr![Any::of(s!("troll")), Any::of(Beasts::st().TROLL.clone())], arr![Any::of(s!("minotaur")), Any::of(Beasts::st().BULL.clone())],
            arr![Any::of(s!("gargoyle")), Any::of(Beasts::st().STONER.clone())], arr![Any::of(s!("wraith")), Any::of(Beasts::st().SHADE.clone())],
            arr![Any::of(s!("root colossus")), Any::of(Beasts::st().ROOTED.clone())], arr![Any::of(s!("tollkeeper")), Any::of(Beasts::st().TOLLER.clone())],
            arr![Any::of(s!("vesper lich")), Any::of(Beasts::st().LICH.clone())], arr![Any::of(s!("briar hag")), Any::of(Beasts::st().HAGGARD.clone())],
            arr![Any::of(s!("pale sexton")), Any::of(Beasts::st().SEXTON.clone())], arr![Any::of(s!("gutterkin")), Any::of(Beasts::st().GUTTER.clone())],
            arr![Any::of(s!("wax pilgrim")), Any::of(Beasts::st().WAX.clone())], arr![Any::of(s!("saltbound")), Any::of(Beasts::st().SALT.clone())],
            arr![Any::of(s!("belfry drake")), Any::of(Beasts::st().DRAKE.clone())]].iter() { Models::measure(&b[0].clone().take::<Str>(),
            &b[1].clone().take::<Ref<Biped>>()); }
        let t: List<Ref<T>> = List::new();
        t.add(T::new(&s!("hero"), &fun!(move || Bare::body(&Dress::st().HERO, true, 0, true))));
        t.add(T::new(&s!("hair0"), &fun!(move || Dress::hair(0, false))));
        for i in 0..12 {
            let k: i32 = i;
            t.add(T::new(&cat!("folk", k), &{
                let this = me(self);
                fun!(move || this.folk(k % 2 == 0, k / 2 % 3, k > 5))
            }));
        }
        for h in arr![s!("straw"), s!("hood"), s!("cap"), s!("scarf"), s!("circlet"), s!("bandana"), s!("wizard"), s!("turban"), s!("chef"), s!("goggles"),
            s!("flowers"), s!("beret"), s!("feather"), s!("veil")].iter() {
            t.add(T::new(&cat!("wear_", h), &{
                let h = h.clone();
                let this = me(self);
                fun!(move || this.wear(&h))
            }));
        }
        for i in 0..5 {
            let k: i32 = i;
            t.add(T::new(&Lizard::key(i), &fun!(move || Lizard::body(k))));
        }
        t.add(T::new(&s!("gruk"), &{
            let this = me(self);
            fun!(move || this.gruk())
        }));
        t.add(T::new(&s!("boneling"), &{
            let this = me(self);
            fun!(move || this.boneling())
        }));
        t.add(T::new(&s!("golem"), &{
            let this = me(self);
            fun!(move || this.golem())
        }));
        t.add(T::new(&s!("wolf"), &{
            let this = me(self);
            fun!(move || this.wolf())
        }));
        t.add(T::new(&s!("sheep"), &{
            let this = me(self);
            fun!(move || this.sheep())
        }));
        t.add(T::new(&s!("boar"), &{
            let this = me(self);
            fun!(move || this.boar())
        }));
        t.add(T::new(&s!("deer"), &{
            let this = me(self);
            fun!(move || this.deer())
        }));
        t.add(T::new(&s!("hen"), &{
            let this = me(self);
            fun!(move || this.hen())
        }));
        t.add(T::new(&s!("glob"), &{
            let this = me(self);
            fun!(move || this.glob())
        }));
        t.add(T::new(&s!("cow"), &fun!(move || Herd::cow())));
        t.add(T::new(&s!("pig"), &fun!(move || Herd::pig())));
        t.add(T::new(&s!("rabbit"), &fun!(move || Herd::rabbit())));
        t.add(T::new(&s!("gator"), &fun!(move || Herd::gator())));
        t.add(T::new(&s!("horse"), &fun!(move || Herd::horse())));
        t.add(T::new(&s!("donkey"), &fun!(move || Herd::donkey())));
        t.add(T::new(&s!("camel"), &fun!(move || Herd::camel())));
        t.add(T::new(&s!("bear"), &fun!(move || Herd::bear())));
        t.add(T::new(&s!("cat"), &fun!(move || Herd::cat())));
        for b in arr![arr![Any::of(s!("ogre")), Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::ogre()))], arr![Any::of(s!("troll")),
            Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::troll()))], arr![Any::of(s!("bull")), Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move
            || Beasts::bull()))], arr![Any::of(s!("gargoyle")), Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::gargoyle()))],
            arr![Any::of(s!("wraith")), Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::wraith()))], arr![Any::of(s!("mimic")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::mimic()))], arr![Any::of(s!("weaver")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::weaver()))], arr![Any::of(s!("skitter")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::skitter()))], arr![Any::of(s!("queen")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::queen()))], arr![Any::of(s!("dragon")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::dragon()))], arr![Any::of(s!("crypt hound")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::beast(&s!("crypt hound"), 1.2)))], arr![Any::of(s!("rime lynx")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::beast(&s!("rime lynx"), 1.35)))], arr![Any::of(s!("barrow boar")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::beast(&s!("barrow boar"), 1.8)))], arr![Any::of(s!("root colossus")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().ROOTED, 3.)))], arr![Any::of(s!("tollkeeper")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().TOLLER, 2.2)))], arr![Any::of(s!("vesper lich")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().LICH, 2.45)))], arr![Any::of(s!("briar hag")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().HAGGARD, 1.95)))], arr![Any::of(s!("pale sexton")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().SEXTON, 1.95)))], arr![Any::of(s!("gutterkin")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().GUTTER, 1.25)))], arr![Any::of(s!("wax pilgrim")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().WAX, 1.9)))], arr![Any::of(s!("saltbound")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::walker(&Beasts::st().SALT, 2.)))], arr![Any::of(s!("belfry drake")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::flier(&Beasts::st().DRAKE, 2.1)))], arr![Any::of(s!("iron widow")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::widow()))], arr![Any::of(s!("cave manticore")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::manticore()))], arr![Any::of(s!("catacomb hydra")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::hydra()))], arr![Any::of(s!("mire toad")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::beast(&s!("mire toad"), 1.1)))], arr![Any::of(s!("moon eater")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::moth(&s!("moon eater"), 1.5)))], arr![Any::of(s!("glass basilisk")),
                Any::of::<Fun<dyn Fn() -> Ref<Model>>>(fun!(move || Beasts::beast(&s!("glass basilisk"),
                1.4)))]].iter() { t.add(T::new(&b[0].clone().take::<Str>(), &Cast::cast(&b[1]))); }
        for o in Kin::st().ALL.look() {
            if o.here() {
                t.add(T::new(&o.key(), &{
                    let o = o.clone();
                    fun!(move || Kin::body(&o))
                }));
            }
        }
        let done: Latch = Latch::new(t.size());
        for x in t.iter() {
            jobs.submit(-2, &{
                let x = x.clone();
                let done = done.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            match attempt(|| -> Flow<()> {
                                let s: i64 = nano_time();
                                let m: Ref<Model> = (x.f)();
                                m.finish(&x.n);
                                this.all.put_quiet(x.n.clone(), m.clone());
                                if rt::text::setting_is(&s!("hp.times")) { print!("{}", say!(&s!("  %5d ms %s%n"), (nano_time() - s) / 1000000, x.n)); }
                                #[allow(unreachable_code)] Flow::On
                            }) {
                                Ok(Flow::On) => {}
                                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                Err(e) => { Log::error(&cat!("model ", x.n), &e); }
                            }
                            #[allow(unreachable_code)] Flow::On
                        });
                        done.count_down();
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    }
                })
            });
        }
        {
            let end = attempt(|| -> Flow<()> {
                done.wait();
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Only(ExKind::Interrupted)) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
        self.rect(0, 1.578, 0.0925);
        self.rect(1, 1.578 * Figure::HEAD + Figure::LIFT, 0.0925 * Figure::HEAD);
    }
    pub fn get(&self, n: &Str) -> Ref<Model> {
        let m: Ref<Model> = self.all.get(n);
        if m.is_null() { Ex::text(ExKind::IllegalArgument, &cat!("no model ", n)).throw(); }
        m
    }
    /// A model that is sculpted when first asked for, in the background; null until it is ready.
    pub fn soon(&self, n: &Str, f: &Fun<dyn Fn() -> Ref<Model>>) -> Ref<Model> { self.soon_3(n, f, false) }
    /// done: what f makes needs no finish().
    fn soon_3(&self, n: &Str, f: &Fun<dyn Fn() -> Ref<Model>>, done: bool) -> Ref<Model> {
        let m: Ref<Model> = self.all.get(n);
        if m.is_null() && self.asked.add(n.clone()) {
            self.later.submit(-2, &{
                let f = f.clone();
                let n = n.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let o: Ref<Model> = (f)();
                            if !done { o.finish(&n); }
                            if n.starts_with(&s!("w0")) { Avatar::trim(&o, false); }
                            this.all.put_quiet(n.clone(), o.clone());
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) => { Log::error(&cat!("model ", n), &e); }
                        }
                    }
                })
            });
        }
        m
    }
    /// Clothing or armor for the hero (fit 0), slim (1) and stout (2) villagers, bone walkers (3) and gruks (4).
    pub fn wearable(&self, fit: i32, w: &Ref<Wear>) -> Ref<Model> { self.wearable_3(fit, w, false) }
    /// man: for the hero, sewn for his body instead of hers.
    pub fn wearable_3(&self, fit: i32, w: &Ref<Wear>, man: bool) -> Ref<Model> {
        let plate: bool = w.line() == wear::Line::PLATE && w.slot.get() != wear::Slot::CLOAK;
        let own: bool = plate && w.dye.get() < 0 && Arms::own(w.made.get());
        let kind: i32 = if plate { Arms::st().SUIT[w.made.get()] } else { 0 };
        self.soon(&cat!("w", fit, if man && fit == 0 { s!("m") } else { s!("") }, "/", w.slot.get().ordinal(), "/", w.line().ordinal(), "/",
            w.rarity.get().ordinal(), if plate {
            cat!("/", Arms::st().SETS[kind].clone(), if own { s!("") } else { s!("t") }, if Arms::proud(w) { s!("p") } else { s!("") })
        } else { s!("") }, if Models::has(&w.common()) { cat!("/", w.common()) } else if Models::has(w.name.peek()) { cat!("/",
            w.name.get()) } else { s!("") }), &{
            let w = w.clone();
            fun!(move || {
                let m: Ref<Model> = Dress::wear_7(&Dress::st().FITS[fit].clone(), w.slot.get(), w.line(), w.rarity.get().ordinal(), kind, own, man);
                m.called.set(if w.slot.get() == wear::Slot::HEAD && plate && Arms::proud(&w) { arr![w.name.get(), w.common(),
                    s!("Shrike Helm")] } else { arr![w.name.get(), w.common()] });
                return m.clone();
            })
        })
    }
    /// Everything someone looks like is ready to be drawn.
    pub fn ready(&self, p: &Ref<Person>) -> bool {
        !self.part(&s!("body"), p).is_null() & !self.part(&s!("under"), p).is_null() & !self.part(&s!("hair"), p).is_null() & !self.part(&s!("beard"),
            p).is_null()
    }
    pub fn part(&self, k: &Str, p: &Ref<Person>) -> Ref<Model> {
        // A preset can change again before the worker starts. Build the model for the original cache key.
        let female: bool = p.female.get();
        let ears: i32 = p.ears.get();
        let under: i32 = p.under.get();
        // the painted hair of the new body is cropped hair on the old one
        let hair: i32 = if p.hair.get() == Avatar::SHORT { 1 } else { p.hair.get() };
        let beard: i32 = p.beard.get();
        match k.as_str() {
            "body" => {
                if ears == 0 && female { self.all.get(&s!("hero")) } else {
                    self.soon(&cat!(if female { s!("hero") } else { s!("heroman") }, ears), &fun!(move || Bare::body(&Dress::st().HERO, female, ears, true)))
                }
            }
            "under" => {
                self.soon(&cat!("under", under, female), &fun!(move || Bare::underwear(&Dress::st().HERO, female, under)))
            }
            "hair" => {
                self.soon(&cat!("hair", hair, if female { s!("") } else { s!("m") }), &fun!(move || Dress::hair(hair, !female)))
            }
            "beard" => {
                if beard == 0 { self.all.get(&s!("hero")) } else {
                    self.soon(&cat!("beard", beard, if female { s!("") } else { s!("m") }), &fun!(move || Dress::beard(beard, !female)))
                }
            }
            _ => { Ref::NULL }
        }
    }
    /// The same hair, beard or underwear laid onto the new body.
    pub fn part_on(&self, k: &Str, p: &Ref<Person>) -> Ref<Model> {
        let (man, hair, beard, ears): (bool, i32, i32, i32) = (!p.female.get(), p.hair.get(), p.beard.get(), p.ears.get());
        let m: Str = if man { s!("m") } else { s!("") };
        if k.equals(&s!("under")) {
            let style: i32 = p.under.get();
            return self.on_new(&cat!("under", style, m), man, ears, &fun!(move || Bare::underwear(&Dress::st().HERO, !man, style)), false);
        }
        let hairs: bool = k.equals(&s!("hair"));
        let n: Str = if hairs { cat!("hair", hair, m, "/", ears) } else { cat!("beard", beard, m) };
        self.on_new(&n, man, ears, &fun!(move || if hairs { Dress::hair_close(hair, man) } else { Dress::beard(beard, man) }), false)
    }
    pub fn pierce_on(&self, n: i32, ears: i32, man: bool) -> Ref<Model> { self.on_new(&cat!("pierce", n, "/", ears, man), man, ears, &fun!(move || Dress::pierce(n,
        ears, man)), n < 3) }
    /// jewel: it hangs on the ears.
    fn on_new(&self, n: &Str, man: bool, ears: i32, f: &Fun<dyn Fn() -> Ref<Model>>, jewel: bool) -> Ref<Model> {
        self.soon_3(&cat!("new/", n), &{
            let f = f.clone();
            let n = n.clone();
            fun!(move || {
                let o: Ref<Model> = (f)();
                o.finish(&n);
                if n.starts_with(&s!("under")) { Avatar::trim(&o, true); Avatar::wrap(&o, man); } else if jewel { Avatar::hang(&o, man, ears); } else { Avatar::onto(&o, man, ears, !n.starts_with(&s!("hair"))); }
                o
            })
        }, true)
    }
    // The body of a villager without their clothes (in underwear, always), and the underwear itself.
    /// Some model that was asked for is still being made.
    pub fn busy(&self) -> bool {
        for s in self.asked.to_arr().iter() {
            if !self.all.contains_key(&s) { return true; }
        }
        false
    }
    /// The bodies under everybody's clothes, made in good time.
    pub fn bodies(&self) {
        let p: Ref<Person> = Person::new();
        for i in 0..4 {
            p.female.set(i % 2 == 0);
            self.bare(1 + i / 2, &p);
        }
    }
    pub fn bare(&self, fit: i32, p: &Ref<Person>) -> Ref<Model> {
        self.soon(&cat!("bare", fit, p.female.get()), &{
            let p = p.clone();
            fun!(move || Bare::body(&Dress::st().FITS[fit], p.female.get(), 0, false))
        })
    }
    pub fn under(&self, fit: i32, p: &Ref<Person>) -> Ref<Model> {
        self.soon(&cat!("under", fit, "/", p.under.get(), p.female.get()), &{
            let p = p.clone();
            fun!(move || Bare::underwear(&Dress::st().FITS[fit], p.female.get(), p.under.get()))
        })
    }
    pub fn pierce(&self, n: i32, ears: i32, man: bool) -> Ref<Model> { self.soon(&cat!("pierce", n, "/", ears, man), &fun!(move || Dress::pierce(n, ears,
        man))) }
    pub fn rect(&self, i: i32, y: f64, half: f64) {
        self.face_rects.set(i * 4 + 1, y as f32);
        self.face_rects.set(i * 4 + 2, half as f32);
    }
    pub fn cast(o: &Any) -> Fun<dyn Fn() -> Ref<Model>> { o.take::<Fun<dyn Fn() -> Ref<Model>>>() }
    pub fn model(r: &Ref<Rig>, s: &Ref<Sculpt>, h: f64) -> Ref<Model> {
        let m: Ref<Model> = Model::new();
        m.rig.set(r.clone());
        m.s.set(s.clone());
        m.height.set(h);
        m
    }
    pub fn arm(s: &Ref<Sculpt>, b: &Ref<Biped>, r0: f64, r1: f64, r2: f64, t0: f64, t1: f64, col: i32, k: f64) {
        let sx: f64 = b.shoulder.get();
        let sy: f64 = b.leg.get() + b.torso.get();
        let a: f64 = b.arm.get();
        let ex: f64 = sx + a * 0.25;
        let ey: f64 = sy - a * 0.433;
        if t0 < 0.5 {
            let e: f64 = min(0.5, t1);
            s.cone(&s!("armL"), sx + a * 0.5 * t0, sy - a * 0.866 * t0, 0., sx + a * 0.5 * e, sy - a * 0.866 * e, 0., r0, if e < 0.5 { r1 } else { r1 }, col,
                k).mirror();
        }
        if t1 > 0.5 {
            let q: f64 = max(0.5, t0);
            s.cone(&s!("foreL"), sx + a * 0.5 * q, sy - a * 0.866 * q, 0., sx + a * 0.5 * t1, sy - a * 0.866 * t1, 0., if t0 < 0.5 { r1 } else { r0 }, r2, col,
                k).mirror();
        }
    }
    // ------------------------------------------------------------------ Fernfolk: villagers like little porcelain dolls; tints: cloth, trim, skin
    pub fn folk(&self, stout: bool, ears: i32, man: bool) -> Ref<Model> {
        let b: Ref<Biped> = Cast::st().FOLK.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let f: f64 = if stout { 1.22 } else { 0.94 };
        let ink: i32 = 0xb8a684;
        let lea: i32 = 0x6a4630;
        let dark: i32 = 0x3e2a20;
        let w: i32 = 0xffffff;
        Dress::head_6(&s, ears, 3, Figure::HEAD, Figure::LIFT, man);
        s.group_2(0.0040, Sculpt::SKIN).blend(0.012);
        Fingers::sculpt(&s, &b, 1., w, 0xffd4cc, 0.026);
        s.every(3, 0);
        s.group_2(0.011, Sculpt::KNIT);
        Cast::arm(&s, &b, 0.052, 0.049, 0.043, 0.20, 0.92, 0xd8d2c4, 0.03);
        s.zones(2);
        s.ball(&s!("chest"), 0., 1.045, 0., 0.10, 0.05, 0.075, 0xd8d2c4, 0.03).zone(1);
        s.group_2(0.0105, Sculpt::CLOTH).blend(0.045).ball(&s!("chest"), 0., 0.955, 0.004, 0.142 * f, 0.115, 0.108 * f, w, 0.05).tint(1).ball(&s!("spine"), 0.,
            0.81, 0.014 * f, 0.148 * f, 0.13, 0.124 * f, w, 0.08).tint(1).ball(&s!("hips"), 0., 0.655, 0.004, 0.146 * f, 0.10, 0.120 * f, w,
            0.08).tint(1).cone(&s!("legL"), 0.080, 0.62, 0., 0.100, 0.44, 0., 0.100 * f, 0.118 * f, w, 0.08).tint(1).mirror().cone(&s!("hips"), 0., 0.62, 0.,
            0., 0.46, 0., 0.10, 0.115, w, 0.08).tint(1).box_(&s!("hips"), 0., 0.30, 0., 0.5, 0.11, 0.5, 0.002, w, 0.).hole().cone(&s!("armL"), 0.135, 1.030,
            0., 0.212, 0.967, 0., 0.078, 0.072, w, 0.06).tint(1).mirror();
        s.zones(1);
        s.group_2(0.0062, Sculpt::CLOTH).blend(0.045).ring(&s!("legL"), 0.098, 0.416, 0., 0.114 * f, 0.010, 1., w, 0.014).tint(2).mirror().ball(&s!("armL"),
            0.218, 0.958, 0., 0.077, 0.012, 0.077, w, 0.003).tint(2).turn(0., 0., PI / 6.).mirror().ring(&s!("chest"), 0., 1.072, 0., 0.072, 0.022, 0.9, w,
            0.012).tint(2);
        s.zones(1);
        s.group_2(0.0085, Sculpt::LEATHER).ring(&s!("hips"), 0., 0.715, 0.008 * f, 0.146 * f, 0.020, 0.83, lea, 0.004).box_(&s!("hips"), 0., 0.715, 0.130 * f,
            0.026, 0.022, 0.009, 0.006, 0xd8a848, 0.002).mat(Sculpt::METAL).box_(&s!("hips"), 0.128 * f, 0.665, 0.055, 0.034, 0.042, 0.030, 0.014, dark, 0.006);
        s.zones(1);
        if stout {
            s.group_2(0.0085, Sculpt::CLOTH).blend(0.045).ball(&s!("spine"), 0., 0.81, 0.014 * f, 0.153 * f, 0.135, 0.129 * f, ink, 0.08).ball(&s!("hips"), 0.,
                0.655, 0.004, 0.151 * f, 0.105, 0.125 * f, ink, 0.08).cone(&s!("legL"), 0.080, 0.62, 0., 0.100, 0.47, 0., 0.104 * f, 0.121 * f, ink,
                0.08).mirror().cone(&s!("hips"), 0., 0.62, 0.012, 0., 0.46, 0.012, 0.112, 0.128, ink, 0.08).box_(&s!("hips"), 0.30, 0.7, 0., 0.19, 0.5, 0.5,
                0.01, ink, 0.).hole().mirror().box_(&s!("hips"), 0., 0.7, -0.5, 0.5, 0.6, 0.52, 0.01, ink, 0.).hole().box_(&s!("hips"), 0., 0.36, 0., 0.5,
                0.13, 0.5, 0.01, ink, 0.).hole().zones(1);
        }
        s.group_2(0.0100, Sculpt::CLOTH).cone(&s!("legL"), 0.092, 0.56, 0., 0.098, 0.33, 0.010, 0.076, 0.062, 0x7a6248, 0.03).mirror().cone(&s!("shinL"),
            0.098, 0.33, 0.010, 0.102, 0.16, -0.01, 0.062, 0.052, 0x7a6248, 0.03).mirror();
        s.zones(4);
        s.group_2(0.0085, Sculpt::LEATHER).cone(&s!("shinL"), 0.101, 0.20, -0.008, 0.105, 0.085, -0.02, 0.060, 0.054, lea, 0.02).mirror().ring(&s!("shinL"),
            0.101, 0.205, -0.008, 0.054, 0.016, 1., dark, 0.01).mirror().ball(&s!("footL"), 0.108, 0.056, 0.052, 0.056, 0.052, 0.098, lea,
            0.03).mirror().box_(&s!("footL"), 0.108, 0.012, 0.045, 0.054, 0.012, 0.108, 0.010, dark, 0.01).mirror();
        s.zones(6);
        let m: Ref<Model> = Cast::model(&r, &s, 1.42);
        m.set.set(2);
        m
    }
    pub fn mix(a: i32, b: i32, t: f64) -> i32 {
        let mut r: i32 = 0;
        for s in (0..24).step_by(8) { r |= (((a >> s & 255) as f64 * (1. - t) + (b >> s & 255) as f64 * t) as i32) << s; }
        r
    }
    /// Hats, hair and beards share the villager skeleton and are tinted when drawn.
    pub fn wear(&self, n: &Str) -> Ref<Model> {
        let r: Ref<Rig> = Cast::st().FOLK.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(-1);
        let w: i32 = 0xffffff;
        match n.as_str() {
            "straw" => {
                s.group_2(0.0090, Sculpt::KNIT).ball(&s!("head"), 0., 1.375, -0.01, 0.120, 0.070, 0.118, 0xe6c478, 0.02).ball(&s!("head"), 0., 1.352, -0.01,
                    0.250, 0.014, 0.240, 0xe0ba6a, 0.02).turn(-0.08, 0., 0.).ring(&s!("head"), 0., 1.368, -0.01, 0.120, 0.012, 0.98, 0xc0402e,
                    0.004).mat(Sculpt::CLOTH);
            }
            "hood" => {
                s.group_2(0.0095, Sculpt::CLOTH).ball(&s!("head"), 0., 1.302, -0.014, 0.160, 0.168, 0.156, w, 0.03).tint(2).cone(&s!("head"), 0., 1.42, -0.06,
                    0., 1.48, -0.20, 0.074, 0.012, w, 0.05).tint(2).cone(&s!("head"), 0., 1.16, -0.03, 0., 1.12, -0.02, 0.115, 0.125, w,
                    0.05).tint(2).ball(&s!("head"), 0., 1.255, 0.135, 0.116, 0.135, 0.142, w, 0.).hole().ball(&s!("head"), 0.16, 1.28, -0.02, 0.05, 0.036,
                    0.05, w, 0.).hole().ball(&s!("head"), -0.16, 1.28, -0.02, 0.05, 0.036, 0.05, w, 0.).hole();
            }
            "cap" => {
                s.group_2(0.0088, Sculpt::LEATHER).ball(&s!("head"), 0., 1.335, -0.015, 0.138, 0.090, 0.134, w, 0.02).tint(2).box_(&s!("head"), 0., 1.330,
                    0.150, 0.080, 0.008, 0.050, 0.008, w, 0.02).tint(2).turn(0.18, 0., 0.).ball(&s!("head"), 0., 1.425, -0.015, 0.016, 0.012, 0.016, 0xd8a848,
                    0.004).mat(Sculpt::METAL).ball(&s!("head"), 0., 1.23, 0.06, 0.20, 0.075, 0.20, w, 0.).hole();
            }
            "circlet" => {
                s.group_2(0.0060, Sculpt::METAL).ring(&s!("head"), 0., 1.352, -0.012, 0.134, 0.0085, 0.97, 0xe8b848, 0.002).turn(-0.10, 0.,
                    0.).cone(&s!("head"), 0., 1.342, 0.126, 0., 1.392, 0.122, 0.014, 0.002, 0xe8b848, 0.003).ball(&s!("head"), 0., 1.346, 0.134, 0.014, 0.016,
                    0.009, w, 0.001).mat(Sculpt::GLOSS).tint(1);
            }
            "bandana" => {
                s.group_2(0.0088, Sculpt::CLOTH).ball(&s!("head"), 0., 1.338, -0.012, 0.141, 0.088, 0.139, w, 0.02).tint(2).ring(&s!("head"), 0., 1.322,
                    -0.008, 0.137, 0.012, 0.98, w, 0.008).tint(2).ball(&s!("head"), 0., 1.312, -0.150, 0.024, 0.020, 0.018, w, 0.01).tint(2).cone(&s!("head"),
                    0., 1.312, -0.152, 0.035, 1.235, -0.170, 0.016, 0.024, w, 0.008).tint(2).cone(&s!("head"), 0., 1.312, -0.152, -0.040, 1.245, -0.175, 0.016,
                    0.022, w, 0.008).tint(2).ball(&s!("head"), 0., 1.215, 0.06, 0.20, 0.080, 0.22, w, 0.).hole();
            }
            "wizard" => {
                s.group_2(0.0095, Sculpt::CLOTH).ball(&s!("head"), 0., 1.350, -0.012, 0.245, 0.013, 0.235, w, 0.02).tint(1).turn(-0.05, 0.,
                    0.).cone(&s!("head"), 0., 1.350, -0.012, 0.012, 1.500, -0.040, 0.128, 0.070, w, 0.03).tint(1).cone(&s!("head"), 0.012, 1.500, -0.040,
                    -0.018, 1.620, -0.105, 0.070, 0.034, w, 0.02).tint(1).cone(&s!("head"), -0.018, 1.620, -0.105, 0.010, 1.690, -0.180, 0.034, 0.008, w,
                    0.02).tint(1).ring(&s!("head"), 0., 1.374, -0.014, 0.124, 0.014, 0.98, w, 0.004).tint(2).ball(&s!("head"), 0., 1.378, 0.112, 0.024, 0.024,
                    0.010, 0xf4d060, 0.001).mat(Sculpt::METAL);
            }
            "turban" => {
                s.group_2(0.0092, Sculpt::CLOTH).ring(&s!("head"), 0., 1.348, -0.012, 0.108, 0.044, 1., w, 0.02).tint(2).turn(0.10, 0., 0.10).ring(&s!("head"),
                    0., 1.392, -0.016, 0.080, 0.040, 1., w, 0.02).tint(1).turn(-0.10, 0., -0.14).ball(&s!("head"), 0., 1.432, -0.018, 0.070, 0.034, 0.070, w,
                    0.02).tint(2).ball(&s!("head"), 0., 1.372, 0.136, 0.020, 0.026, 0.012, 0xd83048, 0.002).mat(Sculpt::GLOSS).cone(&s!("head"), 0., 1.395,
                    0.126, 0.012, 1.520, 0.095, 0.012, 0.004, 0xf4f0e6, 0.004);
            }
            "chef" => {
                s.group_2(0.0095, Sculpt::CLOTH).ring(&s!("head"), 0., 1.360, -0.012, 0.112, 0.026, 1., 0xfaf8f2, 0.01).ball(&s!("head"), 0., 1.440, -0.014,
                    0.142, 0.070, 0.138, 0xfcfaf4, 0.02).ball(&s!("head"), 0.07, 1.462, 0.03, 0.072, 0.052, 0.070, 0xffffff, 0.02).ball(&s!("head"), -0.07,
                    1.460, 0.01, 0.074, 0.054, 0.072, 0xffffff, 0.02).ball(&s!("head"), 0.01, 1.468, -0.08, 0.080, 0.052, 0.068, 0xffffff, 0.02);
            }
            "goggles" => {
                s.group_2(0.0072, Sculpt::LEATHER).ring(&s!("head"), 0., 1.342, -0.012, 0.136, 0.010, 0.97, 0x5a3a26, 0.004).turn(-0.10, 0.,
                    0.).ring(&s!("head"), 0.046, 1.366, 0.118, 0.030, 0.009, 1., 0xc88a3c, 0.002).turn(1.25, 0.,
                    0.).mat(Sculpt::METAL).mirror().ball(&s!("head"), 0.046, 1.366, 0.118, 0.027, 0.027, 0.007, 0x8ad8e8, 0.001).turn(-0.32, 0.,
                    0.).mat(Sculpt::GLOSS).mirror();
            }
            "flowers" => {
                s.group_2(0.0070, Sculpt::CLOTH).ring(&s!("head"), 0., 1.350, -0.010, 0.136, 0.011, 0.97, 0x5f9a48, 0.004).turn(-0.10, 0., 0.);
                let c: Arr<i32> = arr![0xe85a6a, 0xfff4e0, 0xf4c040, 0xf09ac0, 0x7aa8f0];
                for i in 0..9 {
                    let a: f64 = i as f64 * 0.698 + 0.35;
                    let x: f64 = a.sin() * 0.138;
                    let z: f64 = a.cos() * 0.134 - 0.010;
                    let y: f64 = 1.352 + a.cos() * 0.014;
                    s.ball(&s!("head"), x, y, z, 0.026, 0.024, 0.026, c[i % 5], 0.004).ball(&s!("head"), x * 1.16, y + 0.004, z * 1.16, 0.010, 0.010, 0.010,
                        0xf8d860, 0.002);
                }
            }
            "beret" => {
                s.group_2(0.0088, Sculpt::KNIT).ball(&s!("head"), -0.030, 1.390, -0.030, 0.158, 0.042, 0.148, w, 0.02).tint(2).turn(0., 0.,
                    0.22).ring(&s!("head"), 0., 1.355, -0.012, 0.124, 0.012, 0.98, w, 0.008).tint(2).cone(&s!("head"), -0.035, 1.425, -0.030, -0.038, 1.452,
                    -0.032, 0.007, 0.005, w, 0.003).tint(2);
            }
            "feather" => {
                s.group_2(0.0088, Sculpt::CLOTH).ball(&s!("head"), 0., 1.345, -0.015, 0.138, 0.080, 0.136, w, 0.02).tint(1).cone(&s!("head"), 0., 1.375, 0.05,
                    0., 1.420, -0.12, 0.085, 0.030, w, 0.03).tint(1).ball(&s!("head"), 0., 1.348, 0.06, 0.115, 0.012, 0.150, w, 0.01).tint(1).turn(0.16, 0.,
                    0.).cone(&s!("head"), 0.120, 1.360, -0.02, 0.175, 1.470, -0.17, 0.012, 0.020, 0xf4f0e6, 0.01).cone(&s!("head"), 0.175, 1.470, -0.17, 0.170,
                    1.510, -0.27, 0.020, 0.003, 0xe8564a, 0.01).ball(&s!("head"), 0., 1.215, 0.06, 0.20, 0.085, 0.22, w, 0.).hole();
            }
            "veil" => {
                s.group_2(0.0095, Sculpt::KNIT).ball(&s!("head"), 0., 1.375, -0.01, 0.120, 0.062, 0.118, 0xe6c478, 0.02).ball(&s!("head"), 0., 1.352, -0.01,
                    0.262, 0.013, 0.255, 0xe0ba6a, 0.02).group_2(0.0100, Sculpt::CLOTH).ball(&s!("head"), 0., 1.250, -0.02, 0.205, 0.150, 0.195, 0xf6f2e6,
                    0.02).ball(&s!("head"), 0., 1.250, -0.02, 0.192, 0.160, 0.182, w, 0.).hole().ball(&s!("head"), 0., 1.262, 0.20, 0.150, 0.125, 0.150, w,
                    0.).hole().ball(&s!("head"), 0., 1.42, 0., 0.3, 0.07, 0.3, w, 0.).hole();
            }
            _ => {
                s.group_2(0.0090, Sculpt::KNIT).ring(&s!("chest"), 0., 1.098, 0.002, 0.088, 0.036, 0.95, w, 0.02).tint(2).cone(&s!("chest"), 0.05, 1.08, 0.085,
                    0.062, 0.92, 0.118, 0.030, 0.034, w, 0.02).tint(2);
            }
        }
        Cast::model(&r, &s, 1.42)
    }
    // ------------------------------------------------------------------ enemies
    pub fn gruk(&self) -> Ref<Model> {
        let b: Ref<Biped> = Cast::st().IMP.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x9a4a6a);
        let skin: i32 = 0x5a7f70;
        let belly: i32 = 0xa8a47c;
        let lea: i32 = 0x5e3f2c;
        let bone: i32 = 0xe8dcc0;
        let cloth: i32 = 0x8a4630;
        s.group_2(0.0085, Sculpt::SKIN).ball(&s!("head"), 0., 1.035, 0.010, 0.128, 0.112, 0.122, skin, 0.03).ball(&s!("head"), 0., 0.985, 0.095, 0.078, 0.052,
            0.078, Cast::mix(skin, belly, 0.4), 0.05).ball(&s!("head"), 0., 1.012, 0.172, 0.030, 0.022, 0.018, 0x3c5a56, 0.014).cone(&s!("head"), 0.10, 1.06,
            -0.01, 0.25, 1.13, -0.06, 0.042, 0.036, skin, 0.03).mirror().cone(&s!("head"), 0.25, 1.13, -0.06, 0.37, 1.10, -0.10, 0.036, 0.006, skin,
            0.02).mirror().ball(&s!("head"), 0.235, 1.124, -0.030, 0.075, 0.020, 0.016, 0xc08a80, 0.01).turn(0., 0., 0.3).mirror().cone(&s!("head"), 0.055,
            1.092, 0.085, 0.100, 1.108, 0.062, 0.022, 0.012, Cast::mix(skin, 0, 0.25), 0.02).mirror().ball(&s!("chest"), 0., 0.80, 0., 0.150, 0.100, 0.112,
            skin, 0.05).ball(&s!("spine"), 0., 0.66, 0.030, 0.150, 0.110, 0.132, belly, 0.06).ball(&s!("hips"), 0., 0.515, 0.008, 0.132, 0.075, 0.110, skin,
            0.06).cone(&s!("chest"), 0., 0.86, 0., 0., 0.95, 0.02, 0.066, 0.062, skin, 0.03);
        Cast::arm(&s, &b, 0.054, 0.044, 0.050, 0., 1., skin, 0.03);
        s.cone(&s!("legL"), 0.085, 0.46, 0., 0.096, 0.25, 0.012, 0.080, 0.056, skin, 0.04).mirror().cone(&s!("shinL"), 0.096, 0.25, 0.012, 0.100, 0.09, -0.02,
            0.052, 0.040, skin, 0.03).mirror().ball(&s!("footL"), 0.108, 0.048, 0.045, 0.050, 0.042, 0.100, skin, 0.03).mirror().cone(&s!("footL"), 0.085,
            0.035, 0.125, 0.080, 0.026, 0.165, 0.020, 0.010, bone, 0.008).mirror().cone(&s!("footL"), 0.125, 0.035, 0.120, 0.132, 0.026, 0.158, 0.020, 0.010,
            bone, 0.008).mirror();
        s.group_2(0.0050, Sculpt::SKIN).blend(0.012);
        Fingers::sculpt(&s, &b, 1., skin, bone, 0.050);
        s.group_2(0.0060, Sculpt::GLOSS).ball(&s!("head"), 0.052, 1.052, 0.110, 0.026, 0.028, 0.018, 0xffd23a, 0.002).mirror().ball(&s!("head"), 0.050, 1.050,
            0.125, 0.009, 0.018, 0.006, 0x1c1420, 0.001).mirror();
        s.group_2(0.0065, Sculpt::BONE).cone(&s!("head"), 0.040, 0.962, 0.150, 0.056, 1.010, 0.176, 0.012, 0.004, bone, 0.004).mirror().cone(&s!("chest"), 0.,
            0.845, 0.112, 0., 0.80, 0.135, 0.014, 0.006, bone, 0.004).cone(&s!("chest"), 0.045, 0.858, 0.102, 0.052, 0.815, 0.120, 0.012, 0.005, bone,
            0.004).mirror().cone(&s!("head"), 0.062, 1.130, 0.040, 0.090, 1.190, 0.030, 0.020, 0.005, bone, 0.006).mirror();
        s.group_2(0.0095, Sculpt::LEATHER).ring(&s!("hips"), 0., 0.565, 0.010, 0.140, 0.020, 0.86, lea, 0.004).cone(&s!("hips"), 0., 0.54, 0.118, 0., 0.36,
            0.135, 0.062, 0.074, cloth, 0.02).mat(Sculpt::CLOTH).cone(&s!("hips"), 0., 0.54, -0.105, 0., 0.37, -0.125, 0.066, 0.076, cloth,
            0.02).mat(Sculpt::CLOTH).ring(&s!("chest"), 0., 0.862, 0.012, 0.088, 0.010, 1.1, lea, 0.003).ring(&s!("chest"), 0., 0.72, 0.010, 0.172, 0.013,
            0.82, lea, 0.004).turn(0., 0., -0.8).ball(&s!("armL"), 0.172, 0.862, 0., 0.076, 0.050, 0.080, lea, 0.01).turn(0., 0., -0.5);
        Cast::model(&r, &s, 1.2)
    }
    pub fn boneling(&self) -> Ref<Model> {
        let b: Ref<Biped> = Cast::st().BONES.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x9a8a70);
        let c: i32 = 0xe6dcc4;
        let d: i32 = 0xb8a888;
        let rag: i32 = 0x4a3a52;
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        s.group_2(0.0070, Sculpt::BONE).ball(&s!("head"), 0., 1.535, -0.004, 0.086, 0.092, 0.098, c, 0.02).box_(&s!("head"), 0., 1.448, 0.040, 0.046, 0.030,
            0.042, 0.016, c, 0.02).ball(&s!("head"), 0.035, 1.522, 0.092, 0.024, 0.026, 0.030, c, 0.).hole().ball(&s!("head"), -0.035, 1.522, 0.092, 0.024,
            0.026, 0.030, c, 0.).hole().ball(&s!("head"), 0., 1.482, 0.100, 0.011, 0.016, 0.020, c, 0.).hole();
        for i in -2..=2 { s.box_(&s!("head"), i as f64 * 0.015, 1.452, 0.086, 0.0025, 0.024, 0.010, 0.001, c, 0.).hole(); }
        s.cone(&s!("chest"), 0., sh - 0.02, -0.03, 0., sh + 0.10, -0.012, 0.020, 0.017, d, 0.01).cone(&s!("hips"), 0., h + 0.02, -0.02, 0., h + 0.10, -0.026,
            0.028, 0.022, d, 0.01).cone(&s!("spine"), 0., h + 0.10, -0.026, 0., h + 0.27, -0.034, 0.022, 0.020, d, 0.01).cone(&s!("chest"), 0., h + 0.27,
            -0.034, 0., sh, -0.034, 0.020, 0.022, d, 0.01);
        for i in 0..4 {
            let y: f64 = sh - 0.045 - i as f64 * 0.052;
            let R: f64 = 0.112 + (if i < 2 { 0.012 * i as f64 } else { 0.012 - 0.008 * (i - 1) as f64 });
            s.ring(&(if i < 3 { s!("chest") } else { s!("spine") }), 0., y, 0.002, R, 0.0115, 0.72, c, 0.008).turn(0.16, 0., 0.);
        }
        s.cone(&s!("chest"), 0., sh - 0.035, 0.082, 0., sh - 0.19, 0.094, 0.014, 0.011, c, 0.01).cone(&s!("chest"), 0.02, sh - 0.008, 0.055, 0.155, sh + 0.004,
            0., 0.012, 0.013, c, 0.008).mirror().ball(&s!("hips"), 0.058, h + 0.035, -0.004, 0.062, 0.050, 0.046, c, 0.02).mirror().ball(&s!("hips"), 0., h
            + 0.01, 0.012, 0.040, 0.026, 0.034, c, 0.02);
        let a: f64 = b.arm.get();
        let sx: f64 = b.shoulder.get();
        s.ball(&s!("armL"), sx, sh, 0., 0.030, 0.030, 0.030, c, 0.01).mirror().cone(&s!("armL"), sx, sh, 0., sx + a * 0.25, sh - a * 0.433, 0., 0.016, 0.015,
            c, 0.01).mirror().ball(&s!("foreL"), sx + a * 0.25, sh - a * 0.433, 0., 0.023, 0.023, 0.023, c, 0.01).mirror().cone(&s!("foreL"), sx + a * 0.25,
            sh - a * 0.433, 0.010, sx + a * 0.5, sh - a * 0.866, 0.009, 0.011, 0.010, c, 0.006).mirror().cone(&s!("foreL"), sx + a * 0.25, sh - a * 0.433,
            -0.011, sx + a * 0.5, sh - a * 0.866, -0.010, 0.010, 0.010, c, 0.006).mirror();
        s.ball(&s!("legL"), 0.085, h, 0., 0.034, 0.034, 0.034, c, 0.01).mirror().cone(&s!("legL"), 0.085, h, 0., 0.095, h * 0.535, 0.012, 0.021, 0.019, c,
            0.01).mirror().ball(&s!("shinL"), 0.095, h * 0.535, 0.014, 0.032, 0.030, 0.032, c, 0.01).mirror().cone(&s!("shinL"), 0.095, h * 0.535, 0.010, 0.10,
            0.085, -0.02, 0.018, 0.015, c, 0.01).mirror().ball(&s!("footL"), 0.104, 0.035, 0.040, 0.034, 0.026, 0.086, c, 0.02).mirror();
        s.group_2(0.0038, Sculpt::BONE).blend(0.008);
        Fingers::sculpt(&s, &b, 0.80, c, -1, 0.017);
        s.group_2(0.0060, Sculpt::GLOW).ball(&s!("head"), 0.035, 1.520, 0.066, 0.013, 0.013, 0.010, 0x7af0ff, 0.002).glow(1.).mirror();
        s.group_2(0.0095, Sculpt::CLOTH).blend(0.05).cone(&s!("hips"), 0., h + 0.05, 0., 0., h - 0.22, 0., 0.098, 0.118, rag, 0.03).ring(&s!("chest"), 0., sh
            + 0.012, -0.01, 0.104, 0.034, 0.86, rag, 0.03).box_(&s!("capeA"), 0., sh + 0.02, -0.08, 0.115, 0.02, 0.011, 0.009, rag, 0.05).sheet(&s!("capeA"),
            0., sh + 0.02, -0.08, 0., sh - 0.22, -0.155, 0.10, 0.13, 0.012, 0.004, rag, 0.02).sheet(&s!("capeB"), 0., sh - 0.22, -0.155, 0.01, sh - 0.43,
            -0.18, 0.13, 0.12, 0.012, 0.008, rag, 0.02).sheet(&s!("capeC"), -0.05, sh - 0.43, -0.18, -0.07, sh - 0.60, -0.195, 0.055, 0.02, 0.011, 0.006, rag,
            0.02).sheet(&s!("capeC"), 0.07, sh - 0.43, -0.18, 0.08, sh - 0.54, -0.19, 0.045, 0.015, 0.011, 0.006, rag, 0.02);
        s.group_2(0.0085, Sculpt::METAL).ball(&s!("armR"), -sx - 0.012, sh + 0.008, 0., 0.066, 0.046, 0.068, 0x8a8078, 0.01).turn(0., 0.,
            0.5).ring(&s!("hips"), 0., h + 0.075, 0., 0.098, 0.014, 0.84, 0x6a4a30, 0.004).mat(Sculpt::LEATHER);
        Cast::model(&r, &s, 1.63)
    }
    pub fn golem(&self) -> Ref<Model> {
        let b: Ref<Biped> = Cast::st().GOLEM.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x6fe8d8);
        let c: i32 = 0x8f8c84;
        let d: i32 = 0x6f6d70;
        let g: i32 = 0x58f0dc;
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        let a: f64 = b.arm.get();
        let sx: f64 = b.shoulder.get();
        s.group_2(0.026, Sculpt::STONE).box_(&s!("chest"), 0., sh - 0.16, 0.02, 0.50, 0.30, 0.34, 0.13, c, 0.08).turn(0.12, 0.05, 0.).box_(&s!("chest"), 0.20,
            sh + 0.10, -0.10, 0.22, 0.14, 0.22, 0.08, d, 0.06).turn(0.2, 0.3, -0.2).box_(&s!("spine"), 0., h + 0.34, 0., 0.32, 0.20, 0.25, 0.09, d,
            0.06).box_(&s!("hips"), 0., h + 0.06, 0., 0.37, 0.17, 0.27, 0.10, c, 0.06).box_(&s!("head"), 0., sh + 0.30, 0.10, 0.20, 0.19, 0.19, 0.06, c,
            0.03).box_(&s!("head"), 0., sh + 0.38, 0.26, 0.19, 0.045, 0.06, 0.03, d, 0.03).box_(&s!("head"), 0., sh + 0.19, 0.22, 0.13, 0.06, 0.09, 0.03, d,
            0.03).box_(&s!("armL"), sx + 0.10, sh + 0.02, 0., 0.25, 0.22, 0.25, 0.10, c, 0.05).turn(0., 0., 0.4).mirror().cone(&s!("armL"), sx + 0.06,
            sh - 0.08, 0., sx + a * 0.25, sh - a * 0.40, 0., 0.15, 0.13, d, 0.05).mirror().box_(&s!("foreL"), sx + a * 0.37, sh - a * 0.64, 0., 0.19, 0.30,
            0.20, 0.09, c, 0.05).turn(0., 0., PI / 6.).mirror().box_(&s!("handL"), sx + a * 0.545, sh - a * 0.94, 0.02, 0.19, 0.17, 0.20, 0.08, d,
            0.04).turn(0., 0., PI / 6.).mirror().cone(&s!("handL"), sx + a * 0.46, sh - a * 0.93, 0.16, sx + a * 0.44, sh - a * 1.02, 0.22, 0.07, 0.05, c,
            0.03).mirror().box_(&s!("legL"), 0.27, h * 0.76, 0., 0.17, 0.24, 0.19, 0.08, d, 0.05).mirror().box_(&s!("shinL"), 0.28, h * 0.34, 0., 0.20, 0.23,
            0.21, 0.08, c, 0.05).mirror().box_(&s!("footL"), 0.29, 0.08, 0.08, 0.21, 0.085, 0.27, 0.05, d, 0.04).mirror();
        s.group_2(0.012, Sculpt::GLOW).ball(&s!("head"), 0.075, sh + 0.305, 0.292, 0.034, 0.020, 0.02, g, 0.002).glow(1.).mirror().ball(&s!("chest"), 0.,
            sh - 0.14, 0.35, 0.10, 0.12, 0.05, g, 0.01).glow(0.9);
        s.group_2(0.016, Sculpt::STONE).ring(&s!("chest"), 0., sh - 0.14, 0.34, 0.125, 0.030, 1., 0xb09a68, 0.01).mat(Sculpt::METAL).turn(PI / 2. + 0.1, 0.,
            0.);
        s.group_2(0.014, Sculpt::GLOW).cone(&s!("armL"), sx + 0.14, sh + 0.18, -0.02, sx + 0.20, sh + 0.40, -0.06, 0.06, 0.008, g,
            0.004).glow(0.5).cone(&s!("armL"), sx + 0.04, sh + 0.18, -0.08, sx + 0.03, sh + 0.33, -0.13, 0.045, 0.006, g, 0.004).glow(0.5).cone(&s!("chest"),
            -0.18, sh + 0.12, -0.2, -0.22, sh + 0.36, -0.30, 0.06, 0.008, g, 0.004).glow(0.5);
        Cast::model(&r, &s, 2.6)
    }
    // ------------------------------------------------------------------ animals
    pub fn legs(s: &Ref<Sculpt>, q: &Ref<Quad>, r0: f64, r1: f64, r2: f64, col: i32, low: i32, hoof: i32, paw: bool) {
        let f: f64 = q.len.get() / 2.;
        let m: f64 = q.leg.get() * 0.52;
        let w: f64 = q.width.get();
        s.cone(&s!("foreL"), w * 0.92, q.leg.get() + q.depth.get() * 0.2, f - 0.02, w, m, f - 0.01, r0, r1, col, 0.03).mirror().cone(&s!("foreloL"), w, m,
            f - 0.01, w, q.hoof.get(), f - 0.03, r1, r2, low, 0.02).mirror().ball(&s!("hindL"), w * 0.85, q.leg.get() + q.depth.get() * 0.1, -f + 0.02,
            r0 * 1.15, q.depth.get() * 1.15, r0 * 1.7, col, 0.05).mirror().cone(&s!("hindL"), w, q.leg.get() * 0.85, -f + 0.01, w, m, -f - 0.05, r0 * 0.95, r1,
            col, 0.03).mirror().cone(&s!("hindloL"), w, m, -f - 0.05, w, q.hoof.get(), -f, r1, r2, low, 0.02).mirror();
        for k in 0..2 {
            let n: Str = if k == 0 { s!("foreftL") } else { s!("hindftL") };
            let z: f64 = if k == 0 { f - 0.03 } else { -f };
            if paw {
                s.ball(&n, w, q.hoof.get() * 0.5, z + 0.018, r2 * 1.25, q.hoof.get() * 0.55, r2 * 1.7, hoof, 0.015).mirror();
            } else {
                s.cone(&n, w, q.hoof.get(), z, w, 0.014, z + 0.018, r2 * 0.98, r2 * 1.25, hoof, 0.004).mat(Sculpt::BONE).mirror();
            }
        }
    }
    pub fn wolf(&self) -> Ref<Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.66);
        q.leg.set(0.52);
        q.depth.set(0.11);
        q.width.set(0.085);
        q.neck_up.set(0.17);
        q.neck_out.set(0.17);
        q.head_len.set(0.24);
        q.head_drop.set(0.06);
        q.tail.set(0.42);
        q.tail_up.set(-0.25);
        q.hoof.set(0.06);
        let r: Ref<Rig> = q.set_rig(&s!("wolf"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let c: i32 = 0x5e6478;
        let l: i32 = 0xc8c4c0;
        let d: i32 = 0x363a4c;
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0095, Sculpt::FUR).blend(0.04).ball(&s!("chest"), 0., b - 0.015, f - 0.09, 0.125, 0.165, 0.185, c, 0.08).ball(&s!("chest"), 0., b - 0.10,
            f - 0.06, 0.085, 0.09, 0.14, l, 0.05).cone(&s!("hips"), 0., b + 0.01, 0.02, 0., b + 0.01, -f + 0.04, 0.112, 0.108, c, 0.10).ball(&s!("hips"), 0., b
            + 0.005, -f + 0.03, 0.108, 0.120, 0.125, c, 0.08).cone(&s!("neck"), 0., b + 0.03, f - 0.02, 0., hx - 0.02, hz - 0.03, 0.122, 0.088, c,
            0.06).cone(&s!("neck"), 0., b - 0.04, f + 0.04, 0., hx - 0.07, hz + 0., 0.085, 0.062, l, 0.04).ball(&s!("head"), 0., hx, hz + 0.03, 0.082, 0.075,
            0.092, c, 0.04).cone(&s!("head"), 0., hx - 0.022, hz + 0.09, 0., hx - 0.045, hz + 0.205, 0.046, 0.028, c, 0.03).cone(&s!("head"), 0., hx - 0.052,
            hz + 0.08, 0., hx - 0.066, hz + 0.185, 0.036, 0.020, l, 0.015).cone(&s!("head"), 0.066, hx - 0.02, hz + 0.01, 0.098, hx - 0.07, hz - 0.04, 0.040,
            0.010, l, 0.03).mirror().cone(&s!("head"), 0.046, hx + 0.055, hz + 0.005, 0.064, hx + 0.150, hz - 0.015, 0.032, 0.006, c,
            0.012).mirror().cone(&s!("tailA"), 0., b + 0.03, -f - 0.05, 0., b - 0.05, -f - 0.27, 0.045, 0.068, c, 0.04).cone(&s!("tailB"), 0., b - 0.05,
            -f - 0.27, 0., b - 0.14, -f - 0.46, 0.066, 0.012, d, 0.04);
        for i in 0..6 {
            s.cone(&(if i < 3 { s!("neck") } else if i < 5 { s!("chest") } else { s!("hips") }), 0., b
                + 0.16 - i as f64 * 0.012 - (if i > 2 { 0.03 } else { 0. }), f + 0.06 - i as f64 * 0.10, 0., b
                + 0.22 - i as f64 * 0.02 - (if i > 2 { 0.03 } else { 0. }), f - 0.02 - i as f64 * 0.10, 0.04, 0.006, d, 0.03);
        }
        Cast::legs(&s, &q, 0.062, 0.036, 0.028, c, l, l, true);
        s.group_2(0.0050, Sculpt::GLOSS).ball(&s!("head"), 0., hx - 0.034, hz + 0.228, 0.017, 0.013, 0.013, 0x1c1a20, 0.002).ball(&s!("head"), 0.047, hx
            + 0.016, hz + 0.092, 0.013, 0.010, 0.013, 0xffb52e, 0.001).glow(0.35).mirror().cone(&s!("head"), 0.020, hx - 0.062, hz + 0.185, 0.022, hx - 0.092,
            hz + 0.188, 0.006, 0.002, 0xf4eee0, 0.001).mirror();
        let m: Ref<Model> = Cast::model(&r, &s, 0.95);
        m.quad.set(q.clone());
        m
    }
    pub fn sheep(&self) -> Ref<Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.48);
        q.leg.set(0.38);
        q.depth.set(0.13);
        q.width.set(0.10);
        q.neck_up.set(0.13);
        q.neck_out.set(0.13);
        q.head_len.set(0.17);
        q.head_drop.set(0.07);
        q.tail.set(0.12);
        q.hoof.set(0.05);
        let r: Ref<Rig> = q.set_rig(&s!("sheep"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let wool: i32 = 0xf6f0e2;
        let sk: i32 = 0x5a4a48;
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        let n: Random = Random::new(4);
        s.group_2(0.0115, Sculpt::KNIT).blend(0.05).ball(&s!("chest"), 0., b + 0.03, 0.12, 0.19, 0.19, 0.20, wool, 0.05).ball(&s!("hips"), 0., b + 0.03, -0.13,
            0.20, 0.19, 0.21, wool, 0.05).ball(&s!("neck"), 0., hx - 0.02, hz - 0.08, 0.11, 0.12, 0.11, wool, 0.05);
        for i in 0..46 {
            let a: f64 = n.next_double() * 6.283;
            let u: f64 = n.next_double() * 1.5 - 0.5;
            let k: f64 = (1. - min(1., u * u * 0.98)).sqrt();
            let z: f64 = (n.next_double() - 0.5) * 0.52;
            s.ball(&(if z > 0. { s!("chest") } else { s!("hips") }), a.cos() * k * 0.165, b + 0.03 + u * 0.15, z + a.sin() * k * 0.07, 0.062, 0.058, 0.062,
                wool, 0.018);
        }
        s.ball(&s!("neck"), 0., hx + 0.075, hz - 0.01, 0.070, 0.050, 0.065, wool, 0.02).ball(&s!("tailA"), 0., b + 0.06, -f - 0.13, 0.055, 0.065, 0.055, wool,
            0.02);
        s.group_2(0.0085, Sculpt::FUR).ball(&s!("head"), 0., hx + 0.005, hz + 0.03, 0.066, 0.070, 0.076, sk, 0.03).cone(&s!("head"), 0., hx - 0.015, hz + 0.07,
            0., hx - 0.052, hz + 0.145, 0.050, 0.036, sk, 0.03).cone(&s!("head"), 0.058, hx + 0.02, hz + 0., 0.135, hx - 0.006, hz - 0.01, 0.026, 0.014, sk,
            0.015).mirror();
        Cast::legs(&s, &q, 0.050, 0.034, 0.027, sk, sk, 0x2c2424, false);
        s.group_2(0.0070, Sculpt::BONE).cone(&s!("head"), 0.050, hx + 0.062, hz - 0.01, 0.098, hx + 0.070, hz - 0.045, 0.024, 0.020, 0xb89868,
            0.01).mirror().cone(&s!("head"), 0.098, hx + 0.070, hz - 0.045, 0.128, hx + 0.030, hz - 0.020, 0.020, 0.014, 0xb89868,
            0.008).mirror().cone(&s!("head"), 0.128, hx + 0.030, hz - 0.020, 0.124, hx - 0.004, hz + 0.035, 0.014, 0.004, 0xb89868, 0.008).mirror();
        s.group_2(0.0055, Sculpt::GLOSS).ball(&s!("head"), 0.053, hx + 0.014, hz + 0.062, 0.013, 0.014, 0.013, 0xe8c050, 0.001).mirror().ball(&s!("head"),
            0.061, hx + 0.014, hz + 0.068, 0.006, 0.010, 0.006, 0x181418, 0.001).mirror();
        let m: Ref<Model> = Cast::model(&r, &s, 0.85);
        m.quad.set(q.clone());
        m
    }
    pub fn boar(&self) -> Ref<Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.56);
        q.leg.set(0.36);
        q.depth.set(0.15);
        q.width.set(0.105);
        q.neck_up.set(0.02);
        q.neck_out.set(0.15);
        q.head_len.set(0.28);
        q.head_drop.set(0.09);
        q.tail.set(0.20);
        q.tail_up.set(0.1);
        q.hoof.set(0.05);
        let r: Ref<Rig> = q.set_rig(&s!("boar"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let c: i32 = 0x7a4c34;
        let d: i32 = 0x3e2824;
        let sn: i32 = 0xd89a88;
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0105, Sculpt::FUR).blend(0.045).ball(&s!("chest"), 0., b + 0.02, 0.10, 0.175, 0.195, 0.23, c, 0.06).ball(&s!("hips"), 0., b - 0.01, -0.15,
            0.155, 0.165, 0.22, c, 0.08).ball(&s!("neck"), 0., hx + 0.01, hz - 0.09, 0.135, 0.145, 0.14, c, 0.06).cone(&s!("head"), 0., hx, hz + 0.01, 0.,
            hx - 0.055, hz + 0.17, 0.105, 0.060, c, 0.04).cone(&s!("head"), 0.072, hx + 0.075, hz + 0., 0.118, hx + 0.150, hz - 0.015, 0.038, 0.008, c,
            0.015).mirror().cone(&s!("tailA"), 0., b + 0.06, -f - 0.08, 0., b + 0.07, -f - 0.19, 0.016, 0.012, d, 0.01).cone(&s!("tailB"), 0., b + 0.07,
            -f - 0.19, 0.02, b + 0.04, -f - 0.27, 0.012, 0.026, d, 0.01);
        for i in 0..9 {
            s.cone(&(if i < 2 { s!("head") } else if i < 4 { s!("neck") } else if i < 7 { s!("chest") } else { s!("hips") }), 0., b + 0.145 + (if i > 1
                && i < 6 { 0.035 } else { 0. }) - (if i > 6 { 0.03 } else { 0. }), hz + 0.02 - i as f64 * 0.075, 0., b + 0.235 + (if i > 1
                && i < 6 { 0.035 } else { 0. }) - (if i > 6 { 0.05 } else { 0. }), hz - 0.05 - i as f64 * 0.075, 0.040, 0.006, d, 0.02);
        }
        Cast::legs(&s, &q, 0.060, 0.040, 0.032, c, d, 0x2a201e, false);
        s.group_2(0.0065, Sculpt::SKIN).ball(&s!("head"), 0., hx - 0.056, hz + 0.222, 0.050, 0.044, 0.024, sn, 0.01).ball(&s!("head"), 0.018, hx - 0.056, hz
            + 0.248, 0.009, 0.013, 0.010, sn, 0.).hole().ball(&s!("head"), -0.018, hx - 0.056, hz + 0.248, 0.009, 0.013, 0.010, sn, 0.).hole();
        s.group_2(0.0060, Sculpt::BONE).cone(&s!("head"), 0.052, hx - 0.085, hz + 0.150, 0.088, hx - 0.050, hz + 0.200, 0.015, 0.011, 0xf2e8d0,
            0.006).mirror().cone(&s!("head"), 0.088, hx - 0.050, hz + 0.200, 0.092, hx + 0.020, hz + 0.205, 0.011, 0.003, 0xf2e8d0, 0.006).mirror();
        s.group_2(0.0055, Sculpt::GLOSS).ball(&s!("head"), 0.074, hx + 0.034, hz + 0.080, 0.013, 0.013, 0.013, 0x1a1216, 0.001).mirror();
        let m: Ref<Model> = Cast::model(&r, &s, 0.8);
        m.quad.set(q.clone());
        m
    }
    pub fn deer(&self) -> Ref<Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.74);
        q.leg.set(0.76);
        q.depth.set(0.13);
        q.width.set(0.085);
        q.neck_up.set(0.42);
        q.neck_out.set(0.17);
        q.head_len.set(0.22);
        q.head_drop.set(0.08);
        q.tail.set(0.14);
        q.tail_up.set(-0.3);
        q.hoof.set(0.07);
        let r: Ref<Rig> = q.set_rig(&s!("deer"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let c: i32 = 0xb87848;
        let l: i32 = 0xf0e0c4;
        let d: i32 = 0x5e4030;
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        let n: Random = Random::new(9);
        s.group_2(0.0100, Sculpt::FUR).blend(0.045).ball(&s!("chest"), 0., b, f - 0.12, 0.118, 0.165, 0.20, c, 0.08).cone(&s!("hips"), 0., b + 0.015, 0.04, 0.,
            b + 0.02, -f + 0.08, 0.112, 0.112, c, 0.10).ball(&s!("hips"), 0., b + 0.01, -f + 0.05, 0.112, 0.135, 0.135, c, 0.08).cone(&s!("chest"), 0.,
            b - 0.075, 0.16, 0., b - 0.055, -0.12, 0.062, 0.060, l, 0.05).cone(&s!("neck"), 0., b + 0.03, f - 0.03, 0., b + q.neck_up.get() * 0.55, f + 0.09,
            0.105, 0.066, c, 0.06).cone(&s!("neck"), 0., b + q.neck_up.get() * 0.55, f + 0.09, 0., hx - 0.03, hz - 0.01, 0.066, 0.056, c,
            0.05).cone(&s!("neck"), 0., b + 0., f + 0.06, 0., b + q.neck_up.get() * 0.6, f + 0.14, 0.055, 0.032, l, 0.04).ball(&s!("head"), 0., hx, hz + 0.02,
            0.058, 0.062, 0.078, c, 0.03).cone(&s!("head"), 0., hx - 0.012, hz + 0.07, 0., hx - 0.060, hz + 0.175, 0.042, 0.028, c, 0.03).cone(&s!("head"), 0.,
            hx - 0.040, hz + 0.08, 0., hx - 0.078, hz + 0.16, 0.026, 0.020, l, 0.015).cone(&s!("head"), 0.046, hx + 0.035, hz - 0.01, 0.140, hx + 0.075,
            hz - 0.04, 0.026, 0.008, c, 0.012).mirror().ball(&s!("tailA"), 0., b + 0.02, -f - 0.11, 0.038, 0.065, 0.035, l, 0.02);
        Cast::legs(&s, &q, 0.058, 0.030, 0.022, c, c, 0x3a2a24, false);
        s.group_2(0.0070, Sculpt::BONE);
        let an: Arr<Arr<f64>> = arr![arr![0.030, 0.055, -0.01, 0.075, 0.16, -0.06], arr![0.075, 0.16, -0.06, 0.150, 0.29, -0.05], arr![0.150, 0.29, -0.05,
            0.165, 0.42, 0.01], arr![0.075, 0.16, -0.06, 0.070, 0.24, 0.03], arr![0.150, 0.29, -0.05, 0.225, 0.36, -0.09], arr![0.112, 0.23, -0.055, 0.115,
            0.33, -0.12]];
        for i in 0..an.len() {
            let a: Arr<f64> = an[i].clone();
            s.cone(&s!("head"), a[0], hx + a[1], hz + a[2], a[3], hx + a[4], hz + a[5], if i == 0 { 0.018 } else if i == 1 { 0.016 } else { 0.013 },
                if i < 2 { 0.015 } else { 0.004 }, 0xd8c09a, 0.008).mirror();
        }
        s.group_2(0.0055, Sculpt::GLOSS).ball(&s!("head"), 0., hx - 0.056, hz + 0.200, 0.020, 0.015, 0.012, 0x241a1c, 0.002).ball(&s!("head"), 0.050, hx
            + 0.008, hz + 0.062, 0.014, 0.016, 0.015, 0x1a1218, 0.001).mirror();
        s.group_2(0.0085, Sculpt::FUR);
        for i in 0..12 {
            let z: f64 = -0.34 + n.next_double() * 0.55;
            let a: f64 = 0.5 + n.next_double() * 0.7;
            s.ball(&s!("hips"), a.sin() * 0.112, b + 0.02 + a.cos() * 0.118, z, 0.017, 0.013, 0.019, l, 0.001).mirror();
        }
        let m: Ref<Model> = Cast::model(&r, &s, 1.5);
        m.quad.set(q.clone());
        m
    }
    pub fn hen_rig() -> Ref<Rig> {
        let r: Ref<Rig> = Rig::new();
        r.bone(&s!("hips"), &Str::NULL, &arr![0., 0.20, 0., 0., 0.24, 0.10, 0.10]).trunk(&arr![s!("hips")]).bone(&s!("neck"), &s!("hips"), &arr![0., 0.26,
            0.09, 0., 0.37, 0.13, 0.05]).cut(0.05).bone(&s!("head"), &s!("neck"), &arr![0., 0.37, 0.13, 0., 0.40, 0.19, 0.045]);
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("leg", n), &s!("hips"), &arr![s as f64 * 0.05, 0.16, 0., s as f64 * 0.055, 0.02, 0.01, 0.02]).cut(0.022).bone(&cat!("wing", n),
                    &s!("hips"), &arr![s as f64 * 0.095, 0.27, 0.04, s as f64 * 0.12, 0.22, -0.10, 0.03]).cut(0.05);
                s -= 2;
            }
        }
        r.bone(&s!("tail"), &s!("hips"), &arr![0., 0.27, -0.10, 0., 0.36, -0.19, 0.03]).soft();
        r
    }
    pub fn hen(&self) -> Ref<Model> {
        let r: Ref<Rig> = Cast::hen_rig().place(&Models::joints(&s!("hen")));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let c: i32 = 0xf4ead6;
        let d: i32 = 0xc87a3c;
        let red: i32 = 0xd8382e;
        let y: i32 = 0xf0a830;
        s.group_2(0.0060, Sculpt::FEATHER).blend(0.03).ball(&s!("hips"), 0., 0.235, 0., 0.098, 0.092, 0.130, c, 0.04).cone(&s!("neck"), 0., 0.27, 0.08, 0.,
            0.37, 0.125, 0.066, 0.042, c, 0.04).ball(&s!("head"), 0., 0.388, 0.138, 0.042, 0.042, 0.044, c, 0.02).cone(&s!("tail"), 0., 0.27, -0.10, 0., 0.37,
            -0.18, 0.045, 0.018, d, 0.04).cone(&s!("tail"), 0., 0.28, -0.10, 0., 0.33, -0.215, 0.040, 0.014, d, 0.03).cone(&s!("legL"), 0.05, 0.175, 0., 0.053,
            0.125, 0.003, 0.038, 0.020, c, 0.02).mirror();
        s.group_2(0.0055, Sculpt::FEATHER).ball(&s!("wingL"), 0.102, 0.245, -0.02, 0.018, 0.052, 0.088, d, 0.01).turn(0.15, 0., 0.).mirror().ball(&s!("wingL"),
            0.106, 0.225, -0.075, 0.013, 0.034, 0.050, d, 0.01).turn(0.3, 0., 0.).mirror();
        s.group_2(0.0042, Sculpt::SKIN).ball(&s!("head"), 0., 0.436, 0.140, 0.009, 0.020, 0.014, red, 0.006).ball(&s!("head"), 0., 0.432, 0.162, 0.008, 0.016,
            0.011, red, 0.006).ball(&s!("head"), 0., 0.428, 0.118, 0.008, 0.015, 0.011, red, 0.006).ball(&s!("head"), 0., 0.356, 0.176, 0.008, 0.015, 0.008,
            red, 0.004).cone(&s!("head"), 0., 0.386, 0.176, 0., 0.378, 0.206, 0.013, 0.003, y, 0.002).cone(&s!("legL"), 0.053, 0.13, 0.003, 0.055, 0.014,
            0.005, 0.008, 0.008, y, 0.002).mirror().cone(&s!("legL"), 0.055, 0.012, 0.005, 0.055, 0.010, 0.052, 0.008, 0.004, y,
            0.004).mirror().cone(&s!("legL"), 0.055, 0.012, 0.005, 0.080, 0.010, 0.040, 0.008, 0.004, y, 0.004).mirror().cone(&s!("legL"), 0.055, 0.012, 0.005,
            0.032, 0.010, 0.040, 0.008, 0.004, y, 0.004).mirror().cone(&s!("legL"), 0.055, 0.012, 0.005, 0.055, 0.010, -0.026, 0.008, 0.004, y, 0.004).mirror();
        s.group_2(0.0036, Sculpt::GLOSS).ball(&s!("head"), 0.034, 0.396, 0.152, 0.0075, 0.0085, 0.0075, 0x1a1414, 0.001).mirror();
        Cast::model(&r, &s, 0.45)
    }
    pub fn glob(&self) -> Ref<Model> {
        let r: Ref<Rig> = Rig::new();
        r.bone(&s!("base"), &Str::NULL, &arr![0., 0.02, 0., 0., 0.18, 0., 0.20]).bone(&s!("mid"), &s!("base"), &arr![0., 0.18, 0., 0., 0.34, 0.,
            0.20]).bone(&s!("top"), &s!("mid"), &arr![0., 0.34, 0., 0., 0.56, 0., 0.14]).cut(0.20).trunk(&arr![s!("base"), s!("mid")]);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let w: i32 = 0xffffff;
        s.stump.set(0x9ae08a);
        s.group_2(0.0110, Sculpt::JELLY).blend(0.07).ball(&s!("base"), 0., 0.11, 0., 0.31, 0.125, 0.31, w, 0.06).tint(1).ball(&s!("mid"), 0., 0.24, 0., 0.265,
            0.18, 0.265, w, 0.10).tint(1).ball(&s!("top"), 0., 0.37, 0., 0.185, 0.14, 0.185, w, 0.10).tint(1).cone(&s!("top"), 0., 0.46, 0., 0.02, 0.585,
            -0.03, 0.075, 0.016, w, 0.05).tint(1);
        s.group_2(0.0065, Sculpt::GLOSS).ball(&s!("mid"), 0.082, 0.30, 0.222, 0.036, 0.050, 0.022, 0x20182a, 0.002).mirror().ball(&s!("mid"), 0.092, 0.322,
            0.242, 0.011, 0.014, 0.007, 0xffffff, 0.001).glow(0.4).mirror();
        s.group_2(0.0080, Sculpt::GLOSS).ball(&s!("mid"), 0., 0.225, 0.252, 0.050, 0.016, 0.016, 0x5a2a4a, 0.002);
        Cast::model(&r, &s, 0.6)
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Model {
    pub rig: Var<Ref<Rig>>,
    pub near: Var<Ref<bodies::Mesh>>,
    pub far: Var<Ref<bodies::Mesh>>,
    pub height: Var<f64>,
    pub scale: Var<f64>,
    /// Which kind of living face it has, for Renderer.faceRects: 0 none, 1 hero, 2 villagers.
    pub set: Var<i32>,
    pub quad: Var<Ref<Quad>>,
    /// How far its jaws open, in radians.
    pub gape: Var<f64>,
    /// Many legs, or wings, for the bodies that have them.
    pub crawl: Var<Ref<Crawler>>,
    pub wings: Var<Ref<Wings>>,
    pub s: Var<Ref<Sculpt>>,
    /// Names a model in art/models may have for this; and whether there was one.
    pub called: Var<Arr<Str>>,
    pub modelled: Var<bool>,
    pub soft: Var<bool>,
    pub box_: Var<Arr<f32>>,
}
impl rt::Obj for Model {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 155, name: "hp.Cast$Model", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.near, to);
        rt::cycles::see(&self.far, to);
        rt::cycles::see(&self.quad, to);
        rt::cycles::see(&self.crawl, to);
        rt::cycles::see(&self.wings, to);
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.called, to);
        rt::cycles::see(&self.box_, to);
    }
}
#[allow(dead_code)]
impl Model {
    pub fn new() -> Ref<Model> {
        let it = Ref::<Model>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.scale.set(1.);
        self.gape.set(0.5);
    }
    /// The colour a creature brings, as strong as its model takes it: painted ones only lean towards it.
    pub fn hue(&self, c: i32) -> i32 {
        if !self.soft.get() || (c as u32 >> 24) as i32 == 0xfd { return c; }
        if c & 0xffffff == 0 { return 0xffffff; }
        let r: i32 = c >> 16 & 255;
        let g: i32 = c >> 8 & 255;
        let b: i32 = c & 255;
        let m: i32 = max(r, max(g, b));
        let k: f64 = 0.58 + 0.42 * m as f64 / 255.;
        let h: f64 = 0.5 / m as f64;
        0xfe000000_u32 as i32 | ((255. * k * (0.5 + r as f64 * h)) as i32) << 16 | ((255. * k * (0.5 + g as f64 * h)) as i32) << 8 | (255. * k * (0.5
            + b as f64 * h)) as i32
    }
    /// Smallest and largest corner in the rest pose.
    pub fn bounds(&self) -> Arr<f32> { self.box_.get() }
    pub fn finish(&self, name: &Str) {
        for m in arr![name.clone(), Cast::st().ALSO.get_or_default(name, name.clone()),
            if name.starts_with(&s!("lizard")) { Lizard::st().NAMES[name.char_at(6) as i32 - '0' as u16 as i32].clone() } else { name.clone() }].iter() {
            let o: Ref<models::Made> = Models::bound(&m, self.rig.peek());
            if !o.is_null() {
                self.near.set(o.near.clone());
                self.far.set(o.far.clone());
                self.modelled.set(true);
                self.soft.set(!Models::full(&m));
                self.s.set(Ref::NULL);
                let z: Map<Str, Any> = Models::size(&m);
                if !z.is_null() { self.gape.set(Json::num(&z.get(&s!("gape")), self.gape.get())); }
                self.box_();
                return;
            }
        }
        let q: Arr<Ref<bodies::Mesh>> = self.s.get().build_2(name, &arr![1., 2.1]);
        self.near.set(q[0].clone());
        self.far.set(q[1].clone());
        self.s.set(Ref::NULL);
        for m in (if !self.called.peek().is_null() { self.called.get() } else if name.matches(&s!("hero.*|under.*|hair.*|beard.*|folk.*|w[0-9]/.*")) { Arr::<Str>::new(0) } else { arr![name.clone(), Cast::st().ALSO.get_or_default(name, name.clone())] }).iter() {
            let o: Ref<models::Made> = Models::fit(&m, self.near.peek(), models::How::WORN);
            if !o.is_null() {
                self.near.set(o.near.clone());
                self.far.set(o.far.clone());
                self.modelled.set(true);
                break;
            }
        }
        self.box_();
    }
    pub fn box_(&self) {
        let b: Arr<f32> = arr![9., 9., 9., -9., -9., -9.];
        {
            let mut i: i32 = 0;
            while i < self.near.peek().v.peek().len() {
                for k in 0..3 {
                    let c: f32 = f32::from_bits(self.near.peek().v.peek()[i + k] as u32);
                    b.set(k, min(b[k], c));
                    b.set(k + 3, max(b[k + 3], c));
                }
                i += Bodies::VERT;
            }
        }
        self.box_.set(b.clone());
    }
}

#[derive(Default)]
#[repr(C)]
pub struct T {
    pub n: Str,
    pub f: Fun<dyn Fn() -> Ref<Model>>,
}
impl rt::Obj for T {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 156, name: "hp.Cast$1T", above: &[] };
}
#[allow(dead_code)]
impl T {
    pub fn new(n: &Str, f: &Fun<dyn Fn() -> Ref<Model>>) -> Ref<T> { Ref::new(T { n: n.clone(), f: f.clone() }) }
}

