#[allow(unused_imports)]
use crate::prelude::*;

/// For developers only, and off unless the game starts with -Dhp.finder=true: F6 chooses a kind of place, F7 says where the nearest one is, F8 goes there.
/// The log keeps every answer with its lasting number, so that somebody else finds the same place.
#[derive(Default)]
#[repr(C)]
pub struct Finder {
    pub g: Fin<Ref<Game>>,
    pub kind: Var<i32>,
    pub landing: Var<i32>,
    pub to: Var<Ref<Site>>,
}
impl rt::Obj for Finder {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 218, name: "hp.Finder", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.to, to);
    }
}
/// What all of `Finder` share.
#[derive(Default)]
pub struct FinderStatics {
    pub ON: Fin<bool>,
    pub KINDS: Fin<Arr<Str>>,
}
static FINDER_STATICS: rt::shared::Statics<FinderStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Finder {
    #[inline]
    pub fn st() -> &'static FinderStatics { FINDER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FinderStatics) {
        Fin::init(&st.ON, rt::text::setting_is(&s!("hp.finder")));
        Fin::init(&st.KINDS, arr![s!("hamlet"), s!("village"), s!("town"), s!("large_town"), s!("ruin"), s!("dungeon"), s!("bunker"), s!("lake"), s!("cold_lake"), s!("river"), s!("waterfall"), s!("lagoon"), s!("kelp_shelf")]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Finder> {
        let it = Ref::<Finder>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.kind.set(1);
        Fin::init(&self.g, g.clone());
    }
    pub fn keys(&self) {
        if self.g.win.pressed(keyc::GLFW_KEY_F6) {
            self.kind.set((self.kind.get() + 1) % Finder::st().KINDS.len());
            self.g.toast(&cat!("Finder: ", Finder::st().KINDS[self.kind.get()].replace_char('_' as u16, ' ' as u16)));
        }
        let go: bool = self.g.win.pressed(keyc::GLFW_KEY_F8);
        if !go && !self.g.win.pressed(keyc::GLFW_KEY_F7) { return; }
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let s: Ref<Site> = Finder::nearest(&self.g.world.peek().gen_(), &Finder::st().KINDS[self.kind.get()].clone(), a.m.x(), a.m.z());
        if s.is_null() {
            self.g.toast(&cat!("No ", Finder::st().KINDS[self.kind.get()].replace_char('_' as u16, ' ' as u16), " within 6000 blocks"));
            return;
        }
        let at: Str = cat!(round(s.x), " ", round(s.y), " ", round(s.z));
        Log::info(&cat!("finder: ", Finder::st().KINDS[self.kind.get()].clone(), " ", s.id, " \"", s.name, "\" (", s.about, ") at ", at, ", ", round(s.far),
            " blocks away, seed ", self.g.seed.get(), ", version ", Updates::installed()));
        self.g.toast(&cat!(s.name, ", ", at, ", ", round(s.far), " blocks"));
        if go {
            a.m.set_x(s.x);
            a.m.set_y(s.y + 0.1);
            a.m.set_z(s.z);
            a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
            a.m.set_fell(0.);
            self.landing.set(90);
            self.to.set(s.clone());
        }
    }
    /// Holds the hero until the ground is there.
    pub fn step(&self) {
        if self.landing.get() <= 0 { return; }
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if !self.g.world.peek().ready(self.to.peek().x, self.to.peek().z) {
            a.m.set_x(self.to.peek().x);
            a.m.set_y(self.to.peek().y + 0.1);
            a.m.set_z(self.to.peek().z);
            a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
            a.m.set_fell(0.);
            return;
        }
        let y: f64 = self.g.world.peek().floor(self.to.peek().x, self.to.peek().y + 3., self.to.peek().z);
        if self.landing.get() == 90 && y > 0. { a.m.set_y(y + 0.05); }
        a.m.set_fell(0.);
        self.landing.sub(1);
    }
    /// The nearest water of a kind, or null within 6000 blocks: on its surface, or in front of a fall.
    pub fn water(q: &Ref<Gen>, kind: &Str, x: f64, z: f64) -> Ref<Site> {
        let site = |x: f64, y: f64, z: f64, px: f64, pz: f64| Site::new(&cat!("water:", x as i32, ":", z as i32), kind, &s!("water"), x + 0.5, y, z + 0.5, hypot(x - px, z - pz));
        if kind.equals(&s!("waterfall")) {
            let (cx, cz) = ((x / 32.).floor() as i32, (z / 32.).floor() as i32);
            for r in 0..90i32 {
                for i in -r..=r {
                    for j in (-r..=r).filter(|j| i.abs().max(j.abs()) == r) {
                        let f = q.rivers.falls_near((cx + i) * 32, (cz + j) * 32);
                        for k in (0..f.len()).step_by(8) {
                            let v: [f64; 7] = std::array::from_fn(|n| f[k + n as i32] as f64);
                            if v[5] - v[6] >= 5. {
                                return site(v[0] + v[2] * 14., v[6] + 3., v[1] + v[3] * 14., x, z);
                            }
                        }
                    }
                }
            }
            return Ref::NULL;
        }
        let (o, sea) = (gen_::Col::new(), Blocks::SEA as f64);
        for (step, from, to) in [(40., 0i32, 15i32), (150., 4, 40)] {
            for r in from..to {
                for i in -r..=r {
                    for j in (-r..=r).filter(|j| i.abs().max(j.abs()) == r) {
                        let (px, pz) = (x + i as f64 * step, z + j as f64 * step);
                        q.column(px, pz, &o);
                        let h = o.h.get();
                        // the sea has no level of its own in a column
                        let level = if o.wl.get() < 0. && o.land.get() < 0.5 && h < sea { sea - 0.12 } else { o.wl.get() };
                        if level < sea - 0.5 || o.fall.get() > 0. {
                            continue;
                        }
                        let (deep, flow, fresh) = (level - h, hypot(o.fx.get(), o.fz.get()), o.land.get() > 0.5 && o.near.get() > 0.);
                        let salt = !fresh && (level - sea).abs() < 0.3;
                        let is = match kind.as_str() {
                            "river" => fresh && flow > 0.45 && deep > 1.2 && o.ww.get() > 3.5,
                            "lake" => fresh && flow < 0.02 && deep > 2.2 && level > sea + 1. && o.T.get() >= -0.15,
                            "cold_lake" => fresh && flow < 0.02 && deep > 2.2 && level > sea + 1. && o.T.get() < -0.15,
                            "lagoon" => salt && deep > 2. && deep < 5. && o.T.get() > 0.22,
                            _ => salt && deep > 7. && deep < 14.,
                        };
                        if is {
                            return site(px.floor(), level, pz.floor(), x, z);
                        }
                    }
                }
            }
        }
        Ref::NULL
    }
    /// The nearest place of a kind, or null within 6000 blocks.
    pub fn nearest(q: &Ref<Gen>, kind: &Str, x: f64, z: f64) -> Ref<Site> {
        let mut best: Ref<Site> = Ref::NULL;
        let size: i32 = List::of_arr(&Finder::st().KINDS).index_of(kind);
        if size > 6 { return Finder::water(q, kind, x, z); }
        {
            let mut r: f64 = 900.;
            while r <= 6000. && best.is_null() {
                if size < 4 {
                    let C: i32 = q.spacing();
                    {
                        let mut i: i32 = ((x - r) / C as f64).floor() as i32;
                        while i as f64 <= ((x + r) / C as f64).floor() {
                            {
                                let mut j: i32 = ((z - r) / C as f64).floor() as i32;
                                while j as f64 <= ((z + r) / C as f64).floor() {
                                    'c1: {
                                        let s: Ref<town::Site> = q.site(i, j);
                                        if s.is_null() || s.size.get() != size { break 'c1; }
                                        let d: f64 = hypot(s.x.get() as f64 - x, s.z.get() as f64 - z);
                                        if d < r && (best.is_null() || d < best.far) {
                                            let t: Ref<Town> = q.town_at(s.x.get() as f64, s.z.get() as f64, 5.);
                                            let p: Arr<f64> = if t.is_null() || t.spots.is_empty() { arr![s.x.get() as f64 + 0.5, s.y.get() as f64,
                                                s.z.get() as f64 + 0.5] } else { t.spots.get(0) };
                                            best = Site::new(&cat!("settlement:", i, ":", j), s.name.peek(), &s.about(), p[0], p[1], p[2], d);
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            i += 1;
                        }
                    }
                } else if size == 4 {
                    for u in q.ruins_near(x, z, r).iter() {
                        let d: f64 = hypot(u.x.get() as f64 - x, u.z.get() as f64 - z);
                        if d < r && (best.is_null() || d < best.far) {
                            best = Site::new(&cat!("ruin:", u.x.get(), ":", u.z.get()), &u.name, &Ruin::st().EVENTS[u.event.get()], u.start[0] as f64 + 0.5,
                                u.start[1] as f64 + 0.2, u.start[2] as f64 + 0.5, d);
                        }
                    }
                } else {
                    for s in q.deep_near(x, z, r).iter() {
                        let n: i32 = s.type_.get().ordinal();
                        if if size == 5 { n < 12 || n > 14 } else { n < 15 } { continue; }
                        let d: f64 = hypot(s.x.get() as f64 - x, s.z.get() as f64 - z);
                        if d >= r || !best.is_null() && d >= best.far { continue; }
                        let u: Ref<Dungeon> = q.dungeon(&s);
                        if !u.is_null() {
                            best = Site::new(&cat!("deep:", s.type_.get().name().to_lower_case(), ":", s.x.get(), ":", s.z.get()), s.name.peek(), &s.about(),
                                u.door.peek()[0] as f64 + 0.5, u.door.peek()[1] as f64 + 0.2, u.door.peek()[2] as f64 + 0.5, d);
                        }
                    }
                }
                r = if r < 6000. { min(6000., r * 1.9) } else { 6001. };
            }
        }
        best
    }
}

/// One place: its lasting number, its name, a safe spot to arrive at and how far that is.
#[derive(Default)]
#[repr(C)]
pub struct Site {
    pub id: Str,
    pub name: Str,
    pub about: Str,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub far: f64,
}
impl rt::Obj for Site {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 219, name: "hp.Finder$Site", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.id, &o.id) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.about, &o.about) && rt::Key::same(&self.x, &o.x)
            && rt::Key::same(&self.y, &o.y) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.far, &o.far))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.id)),
            rt::Key::hash(&self.name)), rt::Key::hash(&self.about)), rt::Key::hash(&self.x)), rt::Key::hash(&self.y)), rt::Key::hash(&self.z)),
            rt::Key::hash(&self.far)))
    }
}
#[allow(dead_code)]
impl Site {
    pub fn new(id: &Str, name: &Str, about: &Str, x: f64, y: f64, z: f64, far: f64) -> Ref<Site> { Ref::new(Site { id: id.clone(), name: name.clone(),
        about: about.clone(), x, y, z, far }) }
}

