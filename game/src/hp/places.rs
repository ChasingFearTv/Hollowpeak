#[allow(unused_imports)]
use crate::prelude::*;

/// Life in the buildings that stand alone: who holds them, what their people ask for, and what the hero may use there.
#[derive(Default)]
#[repr(C)]
pub struct Places {
    pub g: Fin<Ref<Game>>,
    pub t: Var<f64>,
    pub look_t: Var<f64>,
    pub close: Vol<List<Ref<Place>>>,
    pub busy: Vol<bool>,
    /// The place the hero is in, or null.
    pub here: Var<Ref<Place>>,
    /// Ruined towns close by, and the one the hero is in.
    pub fallen: Vol<List<Ref<Ruin>>>,
    pub posts: Vol<List<Ref<trail::Post>>>,
    pub ruin: Var<Ref<Ruin>>,
    // ------------------------------------------------------------ the peace of the lizard folk
    /// Until when a village is angry with the hero, by its key.
    pub anger: Fin<Map<i64, f64>>,
    /// Who has fallen already, by place. Forgotten when the game ends: whoever leaves half done finds the watch refilled.
    pub lost: Fin<Map<i64, Arr<i32>>>,
    pub master: Var<Str>,
    pub lairs: Vol<List<Ref<Place>>>,
    pub seeking: Vol<bool>,
    pub sought: Var<f64>,
}
impl rt::Obj for Places {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 342, name: "hp.Places", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        self.close.see(to);
        rt::cycles::see(&self.here, to);
        self.fallen.see(to);
        self.posts.see(to);
        rt::cycles::see(&self.ruin, to);
        rt::cycles::see(&self.anger, to);
        rt::cycles::see(&self.lost, to);
        self.lairs.see(to);
    }
}
/// What all of `Places` share.
#[derive(Default)]
pub struct PlacesStatics {
    // ------------------------------------------------------------ lords and tea
    /// What a lord may ask for: item, how many, why.
    pub WISH: Fin<Arr<Arr<Any>>>,
}
static PLACES_STATICS: rt::shared::Statics<PlacesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Places {
    #[inline]
    pub fn st() -> &'static PlacesStatics { PLACES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PlacesStatics) {
        Fin::init(&st.WISH, arr![arr![Any::of(Items::SINEW), Any::of(2), Any::of(s!("Our gate hangs on ropes, and ropes rot. Troll sinew does not"))],
            arr![Any::of(Items::OGREBONE), Any::of(3), Any::of(s!("The mason wants ogre bone for the new beams. I did not ask him twice"))],
            arr![Any::of(Items::SILK), Any::of(4), Any::of(s!("My guards sleep on straw. Weaver silk would keep the cold out"))], arr![Any::of(Items::CHITIN),
            Any::of(4), Any::of(s!("Skitters come up through the well. Bring me their shells, and we both sleep better"))], arr![Any::of(Items::WRAITHCLOTH),
            Any::of(2), Any::of(s!("Something walks the wall at night. Bring me its cloth, so that I know it is gone"))], arr![Any::of(Items::VENOMFANG),
            Any::of(2), Any::of(s!("The healer needs venom to make the cure for venom. I find that unfair, but there it is"))],
            arr![Any::of(Items::DRAGONTOOTH), Any::of(1), Any::of(s!("My grandmother swore she would hang a dragon's tooth over the door. She ran out of time"))]]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Places> {
        let it = Ref::<Places>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.close.set(List::new());
        self.fallen.set(List::new());
        self.posts.set(List::new());
        Fin::init(&self.anger, Map::new());
        Fin::init(&self.lost, Map::new());
        self.master.set(s!(""));
        self.lairs.set(List::new());
        self.sought.set(-99.);
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.posts.set(List::new());
        self.fallen.set(List::new());
        self.ruin.set(Ref::NULL);
        self.close.set(List::new());
        self.lairs.set(List::new());
        self.here.set(Ref::NULL);
        self.anger.clear();
    }
    pub fn tag(p: &Ref<Place>, what: &Str) -> Str { cat!(what, ":", p.site.x.get(), ":", p.site.z.get()) }
    /// What is settled about a place: free (its foes are gone), friend (its lord is content), tea (day).
    pub fn is(&self, p: &Ref<Place>, what: &Str) -> bool { self.g.done.contains(&Places::tag(p, what)) }
    pub fn mark(&self, p: &Ref<Place>, what: &Str) { self.g.done.add(Places::tag(p, what)); }
    /// x, z, type, name of every place the hero has been to.
    pub fn known(&self) -> List<Arr<Any>> {
        let l: List<Arr<Any>> = List::new();
        for d in self.g.done.iter() {
            if d.starts_with(&s!("place:")) {
                let p: Arr<Str> = d.split(&s!(":"));
                l.add(arr![Any::of(parse_int(&p[1].clone())), Any::of(parse_int(&p[2].clone())), Any::of(place::Type::values()[parse_int(&p[3].clone())]),
                    Any::of(p[4].clone()), Any::of(self.g.done.contains(&cat!("free:", p[1].clone(), ":", p[2].clone())))]);
            }
        }
        l
    }
    pub fn learn(&self, p: &Ref<Place>) {
        self.g.done.add(cat!("place:", p.site.x.get(), ":", p.site.z.get(), ":", p.site.type_.get().ordinal(), ":", p.site.name.get()));
    }
    /// Is it on the hero's map already?
    pub fn knows(&self, p: &Ref<Place>) -> bool {
        let t: Str = cat!("place:", p.site.x.get(), ":", p.site.z.get(), ":");
        for d in self.g.done.iter() {
            if d.starts_with(&t) { return true; }
        }
        false
    }
    pub fn held(&self, p: &Ref<Place>) -> bool { !p.foes.is_empty() && !self.is(p, &s!("free")) }
    pub fn update(&self, dt: f64) {
        self.t.sub(dt);
        self.look_t.sub(dt);
        if self.t.get() > 0. { return; }
        self.t.set(0.5);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let w: Ref<World> = self.g.world.get();
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        if self.look_t.get() <= 0. && !self.busy.get() {
            self.look_t.set(2.);
            self.busy.set(true);
            w.jobs.submit(30, &{
                let w = w.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let l: List<Ref<Place>> = List::copy_all(&w.gen_().standing(x, z, 150.));
                            l.add_all(&w.gen_().wells_near(x, z, 60.));
                            let u: List<Ref<Ruin>> = w.gen_().ruins_near(x, z, 190.);
                            let s: List<Ref<trail::Post>> = w.gen_().posts_near(x, z, 60.);
                            if this.g.world.get() == w {
                                this.close.set(l.clone());
                                this.fallen.set(u.clone());
                                this.posts.set(s.clone());
                            }
                            #[allow(unreachable_code)] Flow::On
                        });
                        this.busy.set(false);
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    }
                })
            });
        }
        self.ruin.set(Ref::NULL);
        for u in self.fallen.get().iter() {
            if u.holds(x, z) && a.m.y() > (u.y.get() - 16) as f64 {
                self.ruin.set(u.clone());
                if self.g.done.add(u.tag(&s!("fallen"))) {
                    self.g.done.add(cat!(u.tag(&s!("ruin")), ":", u.event.get(), ":", u.name));
                    self.g.hud.banner(&u.name, &Ruin::st().ABOUT[u.event.get()]);
                    self.g.sound.ui(&s!("goal"), 0.35, 0.7);
                    self.g.player.peek().growth.find(Growth::PLACE);
                }
            }
        }
        self.g.weather.peek().deep.set(Arr::NULL);
        self.here.set(Ref::NULL);
        for p in self.close.get().iter() {
            if p.site.type_.get() == place::Type::DEEPWELL {
                if p.deep(x, a.m.y(), z) && hypot(p.site.x.get() as f64 - x, p.site.z.get() as f64 - z) < 34. {
                    self.here.set(p.clone());
                    let d: Arr<i32> = Deepwell::way(p.site.turns.get());
                    self.g.weather.peek().deep.set(arr![p.fall.peek()[0] as f32, p.fall.peek()[2] as f32, d[0] as f32, d[1] as f32, 2.5,
                        p.fall.peek()[1] as f32 + 9., p.fall.peek()[1] as f32 - 0.2, 0.]);
                    if !self.is(&p, &s!("met")) {
                        self.mark(&p, &s!("met"));
                        self.learn(&p);
                        self.g.hud.banner(p.site.name.peek(), &s!("Village of the lizard folk. Black stone, blue light and running water"));
                        self.g.sound.ui(&s!("goal"), 0.35, 0.8);
                        self.g.player.peek().growth.find(Growth::PLACE);
                    }
                }
                continue;
            }
            let d: f64 = max((p.site.x.get() as f64 - x).abs(), (p.site.z.get() as f64 - z).abs());
            let r: i32 = p.site.type_.get().reach.get();
            if d < (r + 4) as f64 && a.m.y() > (p.top.get() - 6) as f64 { self.here.set(p.clone()); }
            if d < (r + 10) as f64 && a.m.y() > (p.top.get() - 6) as f64 && !self.is(&p, &s!("met")) {
                self.mark(&p, &s!("met"));
                self.learn(&p);
                self.g.hud.banner(p.site.name.peek(), &self.about(&p));
                self.g.sound.ui(&s!("goal"), 0.35, 0.8);
                self.g.player.peek().growth.find(Growth::PLACE);
                if p.site.type_.get().castle() { self.g.goal(&s!("castle")); }
            }
            if d < (r + 52) as f64 && self.held(&p) && self.g.world.peek().ready(p.site.x.get() as f64, p.site.z.get() as f64) { self.garrison(&p); }
        }
    }
    pub fn about(&self, p: &Ref<Place>) -> Str {
        if !p.site.type_.get().lord.get().is_null() {
            return if self.held(p) { p.site.type_.get().about.clone() } else { cat!(p.site.type_.get().label, ". Nobody is home any more") };
        }
        if self.held(p) {
            match p.site.type_.get() {
                place::Type::FALLEN => { s!("Fallen castle. Somebody is still on watch") }
                place::Type::SHRINE => { s!("Stepped shrine. Its keepers do not sleep") }
                place::Type::FORSAKEN => { s!("Forsaken village. Gruks sleep in the empty beds") }
                _ => { s!("Taken by gruks") }
            }
        } else {
            cat!(p.site.type_.get().label, if p.site.state.peek().is_null() { s!("") } else { cat!(" in ", p.site.state.peek().name.get()) })
        }
    }
    pub fn angry(&self, p: &Ref<Place>) -> bool {
        let t: Option<f64> = self.anger.get(&p.site.key.get());
        if t.is_none() { return false; }
        if self.g.clock.get() < t.unwrap_or_else(|| rt::shared::null()) { return true; }
        self.anger.remove(&p.site.key.get());
        for m in self.g.mobs.look() {
            if !m.life.peek().is_null() && m.life.peek().place == *p { m.set_trust(max(0., m.trust())); }
        }
        false
    }
    /// Somebody has raised a hand against one of them: that is a matter for everybody.
    pub fn wrath(&self, m: &Ref<Mob>, by: &Ref<Actor>) {
        let p: Ref<Place> = m.life.peek().place.clone();
        let mut o: Ref<Mob> = Default::default();
        if by.bind_to(&mut o) && !o.life.peek().is_null() && o.life.peek().place == p { return; }
        if *by == self.g.player.peek().a {
            if !self.angry(&p) {
                self.g.toast(&cat!("You have broken the peace of ", p.site.name.get(), ". Leave, or wait until they have calmed down"));
            }
            self.anger.put_quiet(p.site.key.get(), self.g.clock.get() + 100.);
        }
        for o in self.g.mobs.look() {
            if !o.life.peek().is_null() && o.life.peek().place == p && !o.dead() && o.dist(m.up_to::<Actor>()) < 34. && (*o == *m || o.target().is_null()
                || *by == self.g.player.peek().a) { o.rise_actor(by); }
        }
        m.cry(&s!("shout"), 1.);
    }
    // ------------------------------------------------------------ those who hold a place against everybody
    /// For tests.
    pub fn held_2(&self, p: &Ref<Place>, now: bool) { self.garrison(p); }
    pub fn recall(m: &Ref<Mob>) {
        if m.target().is_null() && (hypot(m.m.x() - m.hx(), m.m.z() - m.hz()) > 9. || (m.m.y() - m.hy()).abs() > 5.) && m.m.free_3(m.hx(), m.hy() + 0.05,
            m.hz()) {
            m.m.set_x(m.hx());
            m.m.set_y(m.hy() + 0.05);
            m.m.set_z(m.hz());
            m.m.set_vx(m.m.set_vy(m.m.set_vz(0.)));
        }
    }
    pub fn garrison(&self, p: &Ref<Place>) {
        if self.g.peaceful.get() { return; }
        let present: Arr<bool> = Arr::<bool>::new(p.foes.size());
        for m in self.g.mobs.look() {
            if !m.place.peek().is_null() && m.place.peek().site.key.get() == p.site.key.get() && !m.dead() && m.post.get() >= 0
                && m.post.get() < present.len() {
                present.set(m.post.get(), true);
                if m.lord() { Places::recall(m); }
            }
        }
        let gone: Arr<i32> = self.lost.compute_if_absent(p.site.key.get(), |&k: &i64| {
            let k = Some(k);
            Arr::<i32>::new(p.foes.size())
        });
        let mut any: bool = false;
        for v in gone.iter() { any |= v == 0; }
        if !any {
            self.free(p);
            return;
        }
        {
            let mut i: i32 = 0;
            while i < p.foes.size() {
                'c1: {
                    if gone[i] != 0 || present[i] { break 'c1; }
                    let q: Arr<f64> = p.foes.get(i);
                    if !self.g.world.peek().ready(q[0], q[2]) { break 'c1; }
                    let chief: bool = i == p.foes.size() - 1;
                    let type_: place::Type = p.site.type_.get();
                    let mut y: f64 = self.g.world.peek().floor(q[0], q[1] + 1.4, q[2]);
                    if y < 0. { y = q[1]; }
                    let mut m: Ref<Mob> = Default::default();
                    if !type_.lord.get().is_null() {
                        if !chief {
                            let small: actor::Kind = if type_ == place::Type::MOUND { actor::Kind::BARROW } else {
                                match type_.lord.get() {
                                    actor::Kind::OGRE => { actor::Kind::GUTTER }
                                    actor::Kind::TROLL => { actor::Kind::TOAD }
                                    actor::Kind::BULL => { actor::Kind::BARROW }
                                    _ => { type_.lord.get() }
                                }
                            };
                            let o: Ref<kin::One> = Kin::pick(small, &self.g.rnd);
                            if o.is_null() {
                                gone.set(i, 1);
                                break 'c1;
                            }
                            m = Mob::of(&self.g, small, q[0], y + 0.05, q[2]).kin(&o);
                            m.set_might(0.5);
                        } else {
                            m = Mob::of(&self.g, type_.lord.get(), q[0], y + 0.05, q[2]);
                            m.set_lord(true);
                            m.set_might(1.);
                            {
                                let gr: f64 = Kin::great(&self.g.cast, type_.lord.get());
                                let up: f64 = max(1.12, 1.45 / gr);
                                m.set_scale(m.scale() * up);
                                m.set_size(m.size() * max(1.1, 1.3 / gr));
                                m.m.set_w(m.kind.get().w.get() * min(m.scale(), 1.45 * max(1., gr * 0.75)));
                                m.m.set_h(m.kind.get().h.get() * m.scale());
                            }
                            m.set_max(m.set_hp(m.kind.get().hp.get() * 2.2));
                            if !m.f.peek().is_null() { m.f.peek().weapon.peek().damage.mul(1.2); }
                            m.name.set(type_.lords[floor_mod(p.site.seed.get(), type_.lords.len())].clone());
                            if type_ == place::Type::MOUND {
                                if p.site.name.peek().starts_with(&s!("Barrow of ")) { m.name.set(p.site.name.peek().substring(10)); } else if p.site.name.peek().ends_with(&s!("'s Barrow")) { m.name.set(cat!("King ", p.site.name.peek().substring_to(0, p.site.name.peek().len() - 9))); }
                                m.set_max(m.set_hp(155.));
                                m.hold(&Loot::weapon_4(&Random::new(p.site.seed.get() as i64), items::Type::GREATSWORD, Rarity::RARE, 3.));
                                m.f.peek().weapon.peek().damage.set(7.5);
                            }
                        }
                    } else if type_ == place::Type::FALLEN && chief {
                        let f: Ref<Fiend> = Fiend::new(&self.g, actor::Kind::WRAITH, q[0], y + 0.05, q[2]);
                        f.shadow.set(true);
                        f.set_might(0.8);
                        f.set_max(f.set_hp(f.kind.get().hp.get() * 2.6));
                        f.set_scale(1.2);
                        f.name.set(s!("The Last Castellan"));
                        f.hold(&Loot::weapon_4(&f.rnd, items::Type::GREATSWORD, Rarity::RARE, 3.));
                        f.f.peek().weapon.peek().damage.set(f.kind.get().dmg.get() * 1.25);
                        m = f.up_to::<Mob>().clone();
                    } else {
                        let k: actor::Kind = if type_ == place::Type::FALLEN || type_ == place::Type::SHRINE { actor::Kind::BONELING } else { actor::Kind::GRUK };
                        if !self.g.can_rise(k) {
                            self.g.night_watch(p.site.key.get(), hypot(q[0] - self.g.player.peek().a.m.x(), q[2] - self.g.player.peek().a.m.z()));
                            break 'c1;
                        }
                        m = Mob::new(&self.g, k, q[0], y + 0.05, q[2]);
                        if k == actor::Kind::BONELING { m.set_emerging(1.); }
                        m.set_might(if type_ == place::Type::FALLEN { 0.7 } else { 0.45 });
                        m.arms(3, if chief { 0.8 } else { 0.35 });
                        if chief {
                            m.set_might(1.);
                            m.set_scale(m.scale() * 1.15);
                            m.set_max(m.set_hp(m.kind.get().hp.get() * 2.2));
                            m.name.set(if type_ == place::Type::SHRINE { s!("Keeper of the Steps") } else { s!("Gruk Lookout") });
                            m.hold(&Loot::weapon_4(&m.rnd, if k == actor::Kind::GRUK { items::Type::MACE } else { items::Type::SCYTHE }, Rarity::UNCOMMON, 2.));
                        }
                    }
                    m.set_yaw(q[3]);
                    m.place.set(p.clone());
                    m.post.set(i);
                    m.set_hx(q[0]);
                    m.set_hy(y);
                    m.set_hz(q[2]);
                    self.g.mobs.add(m.clone());
                }
                i += 1;
            }
        }
    }
    pub fn fallen(&self, m: &Ref<Mob>) {
        let p: Ref<Place> = m.place.get();
        let n: Arr<i32> = self.lost.get(&p.site.key.get());
        if !n.is_null() && m.post.get() >= 0 && m.post.get() < n.len() { n.set(m.post.get(), 1); }
        if !p.site.type_.get().lord.get().is_null() {
            if m.lord() {
                self.master.set(m.name.get());
                self.free(&p);
            }
            return;
        }
        let mut left: bool = false;
        if !n.is_null() {
            for v in n.iter() { left |= v == 0; }
        }
        if !left { self.free(&p); }
    }
    /// The lair closest to a point whose master is still at home: x, z, or null.
    pub fn nearest(&self, x: f64, z: f64) -> Arr<f64> {
        let mut b: Arr<f64> = Arr::NULL;
        let mut bd: f64 = 1e18;
        for p in self.lairs.get().iter() {
            if !self.is(&p, &s!("free")) {
                let d: f64 = hypot(p.site.x.get() as f64 - x, p.site.z.get() as f64 - z);
                if d < bd {
                    bd = d;
                    b = arr![p.site.x.get() as f64 + 0.5, p.site.z.get() as f64 + 0.5];
                }
            }
        }
        if !self.seeking.get() && self.g.clock.get() - self.sought.get() > 7. {
            self.seeking.set(true);
            self.sought.set(self.g.clock.get());
            let w: Ref<World> = self.g.world.get();
            w.jobs.submit(40, &{
                let w = w.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let l: List<Ref<Place>> = w.gen_().lairs_near(x, z, 1000.);
                            if this.g.world.get() == w { this.lairs.set(l.clone()); }
                            #[allow(unreachable_code)] Flow::On
                        });
                        this.seeking.set(false);
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    }
                })
            });
        }
        b
    }
    pub fn free(&self, p: &Ref<Place>) {
        if self.is(p, &s!("free")) { return; }
        self.mark(p, &s!("free"));
        self.g.sound.ui(&s!("goal"), 0.7, 0.8);
        self.g.player.peek().growth.gain((if p.site.type_.get() == place::Type::FALLEN { 180 } else { 70 }) as f64);
        self.learn(p);
        match p.site.type_.get() {
            place::Type::FALLEN => {
                self.g.hud.banner(&cat!(p.site.name.get(), " is yours"), &s!("The watch is over. Nobody will take these walls from you"));
                self.g.player.peek().spawn_x.set(p.seat.peek()[0]);
                self.g.player.peek().spawn_y.set(p.seat.peek()[1] + 0.1);
                self.g.player.peek().spawn_z.set(p.seat.peek()[2]);
                self.g.goal(&s!("ruler"));
                self.g.delve.note(p.site.name.peek(), &s!("The castellan has been relieved. The castle belongs to nobody now, so it belongs to whoever sweeps the hall. If I fall, I will wake up here."));
                for i in 0..60 {
                    self.g.fx.add(Fx::STAR, self.g.player.peek().a.m.x() + self.g.rnd.next_gaussian() * 3., self.g.player.peek().a.m.y()
                        + self.g.rnd.next_double() * 4., self.g.player.peek().a.m.z() + self.g.rnd.next_gaussian() * 3., 0., 0.8, 0., 0.14, 2.5,
                        0xffb8d0ff_u32 as i32, 4., -0.1, 0.5);
                }
            }
            place::Type::HEARTH | place::Type::STONE | place::Type::MAZE | place::Type::STRONG | place::Type::HOLLOW | place::Type::MIRE | place::Type::MOUND | place::Type::GROVE | place::Type::TOLL | place::Type::TOMB | place::Type::CLOISTER | place::Type::CRAG | place::Type::BELFRY | place::Type::BRIAR | place::Type::WRECK | place::Type::RIME | place::Type::MOONRING | place::Type::ACRE | place::Type::RAGS | place::Type::CHAPEL => {
                self.g.hud.banner(&cat!(p.site.name.get(), " has no master"), &cat!(if self.master.peek().is_empty() { s!("Its keeper") } else { self.master.get() }, " is gone. What was gathered here is yours"));
                self.g.player.peek().growth.gain(80.);
                self.g.goal(&s!("lair"));
            }
            place::Type::SHRINE => { self.g.hud.banner(&s!("The steps are quiet"), &s!("The way up is open to everybody again")); }
            place::Type::FORSAKEN => {
                self.g.hud.banner(&cat!(p.site.name.get(), " is quiet again"), &s!("Only the wind goes from house to house now"));
            }
            _ => {
                self.g.hud.banner(&cat!(p.site.name.get(), " is free"), &s!("Look through the telescope: the land is yours to see"));
            }
        }
    }
    // ------------------------------------------------------------ things that can be used
    pub fn same(p: &Arr<i32>, x: i32, y: i32, z: i32) -> bool { !p.is_null() && p[0] == x && p[1] == y && p[2] == z }
    /// x, z, event and name of every ruined town the hero has been to.
    pub fn ruins(&self) -> List<Arr<Any>> {
        let l: List<Arr<Any>> = List::new();
        for d in self.g.done.iter() {
            if d.starts_with(&s!("ruin:")) {
                let p: Arr<Str> = d.split(&s!(":"));
                l.add(arr![Any::of(parse_int(&p[1].clone())), Any::of(parse_int(&p[2].clone())), Any::of(parse_int(&p[3].clone())), Any::of(p[4].clone())]);
            }
        }
        l
    }
    /// The ruined town around a place, as far as it is known already.
    pub fn ruin(&self, x: f64, z: f64) -> Ref<Ruin> {
        for u in self.fallen.get().iter() {
            if u.holds(x, z) { return u; }
        }
        Ref::NULL
    }
    pub fn post(&self, x: i32, y: i32, z: i32) -> Ref<trail::Post> {
        for p in self.posts.get().iter() {
            if p.is(x, y, z) { return p; }
        }
        Ref::NULL
    }
    pub fn use_(&self, x: i32, y: i32, z: i32) -> Str {
        if !self.post(x, y, z).is_null() { return s!("read the signpost"); }
        let u: Ref<Ruin> = self.ruin.get();
        if !u.is_null() && Places::same(&u.book, x, y, z) { return s!("read"); }
        let p: Ref<Place> = self.here.get();
        if p.is_null() { Str::NULL } else if Places::same(p.scope.peek(), x, y, z) { s!("look through the telescope") } else if Places::same(p.book.peek(), x,
            y, z) { s!("read") } else { Str::NULL }
    }
    pub fn used(&self, x: i32, y: i32, z: i32) -> bool {
        if self.use_(x, y, z).is_null() { return false; }
        let s0: Ref<trail::Post> = self.post(x, y, z);
        if !s0.is_null() {
            self.g.menu.read(&s!("Signpost"), &s0.text());
            return true;
        }
        let u: Ref<Ruin> = self.ruin.get();
        if !u.is_null() && Places::same(&u.book, x, y, z) {
            let s: Str = Ruin::st().PAGES[u.event.get()].clone();
            if self.g.done.add(u.tag(&s!("ruinread"))) {
                self.g.player.peek().growth.find(Growth::PAGES);
                self.g.delve.note(&u.name, &s);
            }
            self.g.menu.read(&u.name, &s);
            return true;
        }
        let p: Ref<Place> = self.here.get();
        if Places::same(p.book.peek(), x, y, z) {
            if !self.is(&p, &s!("read")) {
                self.mark(&p, &s!("read"));
                self.g.player.peek().growth.find(Growth::PAGES);
                self.g.delve.note(p.site.name.peek(), p.page.peek());
            }
            self.g.menu.read(p.site.name.peek(), p.page.peek());
            return true;
        }
        if self.is(&p, &s!("seen")) {
            self.g.toast(&s!("You know this view already. It is still a good one"));
            return true;
        }
        self.mark(&p, &s!("seen"));
        self.g.goal(&s!("view"));
        self.g.heights.survey(p.site.x.get() as f64, p.site.z.get() as f64, (if p.site.type_.get() == place::Type::LIGHT { 1800 } else { 1500 }) as f64);
        true
    }
    pub fn wish(p: &Ref<Place>) -> Arr<i32> {
        let w: Arr<Any> = Places::st().WISH[floor_mod(p.site.seed.get(), Places::st().WISH.len())].clone();
        arr![w[0].clone().take::<i32>(), w[1].clone().take::<i32>()]
    }
    pub fn owns(&self, m: &Ref<Mob>) -> bool {
        m.kind.get() == actor::Kind::FOLK && !m.life.peek().is_null() && m.town().is_null() && !self.here.peek().is_null()
    }
    /// Talks to the people of a place when they have something of their own to say.
    pub fn talk(&self, m: &Ref<Mob>) -> bool {
        if !self.owns(m) || m.trust() < 0. { return false; }
        let p: Ref<Place> = self.here.get();
        let l: List<Ref<choice::Answer>> = List::new();
        let h: Ref<Player> = self.g.player.get();
        let you: Str = h.a.person.peek().name.get();
        if p.site.type_.get() == place::Type::VILLA && m.job() == Job::INNKEEPER {
            let had: bool = self.is(&p, &cat!("tea", self.g.day.get()));
            if had { return false; }
            l.add(choice::Answer::new(&s!("Sit down for tea"), &s!("Heals you, and leaves you well rested for 30 minutes"), &items::Stack::new_2(Items::STEW,
                1), Hud::TEAL, &{
                let p = p.clone();
                let h = h.clone();
                let m = m.clone();
                let this = me(self);
                fun!(move || {
                    this.mark(&p, &cat!("tea", this.g.day.get()));
                    h.rest();
                    m.act(Gesture::BOW);
                    this.g.toast(&s!("Warm hands, quiet head. You are well rested for 30 minutes"));
                    this.g.sound.ui(&s!("wake"), 0.5, 1.2);
                })
            }));
            l.add(choice::Answer::new(&s!("What do you have to eat?"), &s!("See what the kitchen sells"), &Ref::NULL, Hud::GOLD, &{
                let m = m.clone();
                let this = me(self);
                fun!(move || { this.g.trade(&m); })
            }));
            m.act(Gesture::BOW);
            m.say(1.6);
            self.g.menu.choice.ask(m, m.name.peek(), &cat!("You have walked far, ", you,
                ", one can hear it in the steps. Sit down. The water has just stopped singing, and that is the right moment."), &l);
            return true;
        }
        if p.site.type_.get() != place::Type::CASTLE || m.job() != Job::ELDER { return false; }
        let w: Arr<Any> = Places::st().WISH[floor_mod(p.site.seed.get(), Places::st().WISH.len())].clone();
        let id: i32 = w[0].clone().take::<i32>();
        let n: i32 = w[1].clone().take::<i32>();
        m.act(Gesture::NOD);
        m.say(1.8);
        let name: Str = items::Stack::new_2(id, 1).name();
        if self.is(&p, &s!("friend")) {
            l.add(choice::Answer::new(&s!("I need a bed for the night"), &s!("Rest, heal, and wake up here if you fall"), &items::Stack::new_2(Blocks::BED, 1),
                Hud::TEAL, &{
                let h = h.clone();
                let p = p.clone();
                let this = me(self);
                fun!(move || {
                    h.rest();
                    h.spawn_x.set(p.seat.peek()[0]);
                    h.spawn_y.set(p.seat.peek()[1] + 0.1);
                    h.spawn_z.set(p.seat.peek()[2]);
                    this.g.toast(&cat!("You are well rested, and ", p.site.name.get(), " is your home now"));
                })
            }));
            l.add(choice::Answer::new(&s!("I only came to say hello"), &s!(""), &Ref::NULL, Hud::GOLD, &{
                let m = m.clone();
                fun!(move || { m.act(Gesture::WAVE); })
            }));
            self.g.menu.choice.ask(m, &Places::title(m, &p), &cat!("The gate knows you, ", you, ". So does the kitchen. What can ", p.site.name.get(),
                " do for you?"), &l);
            return true;
        }
        let have: i32 = h.bag.count(id);
        let first: bool = !self.is(&p, &s!("asked"));
        self.mark(&p, &s!("asked"));
        if first {
            self.g.delve.note(p.site.name.peek(), &cat!(Places::title(m, &p), " asked for ", n, " ", name, ". ", w[2].clone(), "."));
        }
        if have >= n {
            l.add(choice::Answer::new(&cat!("Here they are: ", n, " ", name), &s!("Hand them over"), &items::Stack::new_2(id, n), Hud::TEAL, &{
                let h = h.clone();
                let p = p.clone();
                let m = m.clone();
                let this = me(self);
                fun!(move || {
                    h.bag.take(id, n);
                    this.mark(&p, &s!("friend"));
                    let gift: Ref<items::Stack> = Loot::prize(&Random::new(p.site.seed.get() as i64 * 5 + this.g.seed.get() as i64),
                        if this.g.rnd.next_int_below(4) == 0 { Rarity::LEGENDARY } else { Rarity::VERY_RARE }, 4.);
                    if h.bag.room(&gift) {
                        h.bag.add(&gift);
                        this.g.hud.got(&gift);
                    } else { this.g.drop_(&gift, m.m.x(), m.m.y() + 1., m.m.z(), 0., 2., 0.); }
                    this.g.pay(32 + floor_mod(p.site.seed.get(), 28), m.m.x(), m.m.y() + 1., m.m.z());
                    h.growth.gain(120.);
                    m.feel(face::Feel::GLAD, 5.);
                    m.act(Gesture::BOW);
                    this.g.hud.banner(&cat!("Friend of ", p.site.name.get()), &s!("There is always a bed for you behind these walls"));
                    this.g.goal(&s!("friend"));
                    this.g.sound.ui(&s!("goal"), 0.7, 1.);
                })
            }));
        }
        l.add(choice::Answer::new(&(if have >= n { s!("Not yet") } else { s!("I will see what I can do") }),
            &(if have >= n { s!("You need them yourself for now") } else { cat!("You have ", have, " of ", n, " ", name) }), &Ref::NULL, Hud::GOLD, &{
            let m = m.clone();
            fun!(move || { m.act(Gesture::NOD); })
        }));
        self.g.menu.choice.ask(m, &Places::title(m, &p), &cat!(if first { cat!("Welcome to ", p.site.name.get(),
            ". You look like somebody who comes back from places. ") } else { cat!("Back again, ", you, ". ") }, w[2].clone(), ".\nBring me ", n, " ", name,
            ", and you will not leave with empty hands."), &l);
        true
    }
    pub fn title(m: &Ref<Mob>, p: &Ref<Place>) -> Str { cat!(m.name.get(), " of ", p.site.name.get()) }
}

