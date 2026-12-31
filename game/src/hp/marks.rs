#[allow(unused_imports)]
use crate::prelude::*;

/// Places the hero wants to find again: marks set on the map, and the tombstone that stands where the hero fell and keeps
/// everything that was in the bag. The hero can travel to any of them in a cloud of glitter.
#[derive(Default)]
#[repr(C)]
pub struct Marks {
    pub own: Fin<List<Ref<Mark>>>,
    pub graves: Fin<List<Ref<Grave>>>,
    pub g: Fin<Ref<Game>>,
    pub killer: Var<Ref<Actor>>,
    pub buried: Var<bool>,
    pub safe: Var<Arr<f64>>,
    pub mote: Var<f64>,
    pub laid: Var<bool>,
    pub trip: Var<Ref<Trip>>,
    pub goal_col: Fin<Ref<gen_::Col>>,
    pub goal_x: Var<f64>,
    pub goal_z: Var<f64>,
}
impl rt::Obj for Marks {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 302, name: "hp.Marks", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.own, to);
        rt::cycles::see(&self.graves, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.killer, to);
        rt::cycles::see(&self.safe, to);
        rt::cycles::see(&self.trip, to);
        rt::cycles::see(&self.goal_col, to);
    }
}
/// What all of `Marks` share.
#[derive(Default)]
pub struct MarksStatics {
    pub COLORS: Fin<Arr<i32>>,
    pub SHADES: Fin<Arr<Str>>,
}
static MARKS_STATICS: rt::shared::Statics<MarksStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Marks {
    #[inline]
    pub fn st() -> &'static MarksStatics { MARKS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MarksStatics) {
        Fin::init(&st.COLORS, arr![0xffff8a30_u32 as i32, 0xff4fd0e0_u32 as i32, 0xff8ad84a_u32 as i32, 0xffff6a9a_u32 as i32, 0xffb48aff_u32 as i32,
            0xffffd84a_u32 as i32]);
        Fin::init(&st.SHADES, arr![s!("Amber"), s!("Teal"), s!("Leaf"), s!("Rose"), s!("Violet"), s!("Gold")]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Marks> {
        let it = Ref::<Marks>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.own, List::new());
        Fin::init(&self.graves, List::new());
        Fin::init(&self.goal_col, gen_::Col::new());
        self.goal_x.set(1e18);
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.own.clear();
        self.graves.clear();
        self.trip.set(Ref::NULL);
        self.buried.set(self.laid.put(false));
        self.safe.set(Arr::NULL);
        self.killer.set(Ref::NULL);
    }
    /// Everything of the hero's own, for the little map.
    pub fn pins(&self) -> List<Ref<Mark>> {
        if self.graves.is_empty() { return self.own.clone(); }
        let l: List<Ref<Mark>> = List::copy_all(&self.own);
        l.add_all(self.graves.up_to::<Mark>());
        l
    }
    // ------------------------------------------------------------ marks on the map
    /// Marks a place. exact: y is a floor to stand on; otherwise the ground is looked for on arrival.
    pub fn add(&self, name: &Str, x: f64, y: f64, z: f64, exact: bool) -> Ref<Mark> {
        let m: Ref<Mark> = Mark::new();
        m.name.set(name.clone());
        m.x.set(x);
        m.y.set(y);
        m.z.set(z);
        m.exact.set(exact);
        m.color.set(self.own.size() % Marks::st().COLORS.len());
        self.own.add(m.clone());
        self.g.sound.ui(&s!("goal"), 0.4, 1.4);
        m
    }
    /// Marks the spot where the hero stands.
    pub fn here(&self) -> Ref<Mark> {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        for m in self.own.look() {
            if hypot(m.x.get() - a.m.x(), m.z.get() - a.m.z()) < 3. && (m.y.get() - a.m.y()).abs() < 4. {
                self.g.toast(&cat!(m.name.get(), " is marked already"));
                return m.clone();
            }
        }
        let m: Ref<Mark> = self.add(&self.title(a.m.x(), a.m.y(), a.m.z()), a.m.x(), a.m.y(), a.m.z(), true);
        self.g.toast(&cat!("Marked: ", m.name.get(), ". Press M to see it, or to travel back here"));
        self.g.goal(&s!("mark"));
        for i in 0..26 { self.glitter(a.m.x(), a.m.y() + 0.1, a.m.z(), 0.7, m.argb()); }
        m
    }
    /// A name for a place, after what is there.
    pub fn title(&self, x: f64, y: f64, z: f64) -> Str {
        let mut s: Str = Str::NULL;
        let t: Ref<Town> = self.g.world.peek().main.town_at(x, z, 20.);
        if !self.g.places.here.peek().is_null() { s = self.g.places.here.peek().site.name.get(); } else if !self.g.places.ruin.peek().is_null() { s = self.g.places.ruin.peek().name.clone(); } else if !t.is_null() { s = t.site.name.get(); } else if self.g.delve.holds(x, y + 1., z) { s = s!("Dungeon"); } else if y < self.g.world.peek().main.column(x, z, &gen_::Col::new()).h.get() - 8. { s = cat!("Cave, ", max(1., (Blocks::SEA + 8) as f64 - y) as i32, " m down"); } else {
            let mut b: i32 = self.g.world.peek().biome(x, z);
            if b < 0 { b = self.g.world.peek().main.column(x, z, &gen_::Col::new()).bio.get(); }
            // too far away to be loaded
            s = Gen::st().BIOMES[b].clone();
        }
        let mut n: i32 = 1;
        let mut q: Str = s.clone();
        while self.taken(&q) {
            q = cat!(s, " ", { n += 1; n });
        }
        q
    }
    pub fn taken(&self, s: &Str) -> bool {
        for m in self.own.look() {
            if m.name.peek().equals(s) { return true; }
        }
        false
    }
    // ------------------------------------------------------------ falling, and coming back for one's things
    pub fn fell(&self, by: &Ref<Actor>) {
        self.killer.set(by.clone());
        self.buried.set(false);
    }
    pub fn update(&self, dt: f64) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if !a.dead() {
            self.buried.set(false);
            if a.m.ground() && self.g.space.peek().medium(a.m.x(), a.m.y() + 0.2, a.m.z()) == 0 { self.safe.set(arr![a.m.x(), a.m.y(), a.m.z()]); }
        } else if !self.buried.get() && a.die_age() > 1.2 {
            self.buried.set(true);
            self.bury();
        }
        for i in (0..=self.graves.size() - 1).rev() {
            let q: Ref<Grave> = self.graves.get(i);
            q.age.add(dt);
            let d: f64 = hypot(q.x.get() - a.m.x(), q.z.get() - a.m.z());
            if a.dead() || q.age.get() < 2.5 { continue; }
            if !q.kept.peek().is_null() && !q.haunted.get() && d < 46. && (q.y.get() - a.m.y()).abs() < 20. && self.g.world.peek().ready(q.x.get(), q.z.get()) {
                q.haunted.set(true);
                self.g.road.loiter(&q);
            }
            if d < 1.5 && (q.y.get() - a.m.y()).abs() < 2.2 { self.open(&q); }
        }
        self.mote.sub(dt);
        if self.mote.get() < 0. {
            self.mote.set(0.16);
            for q in self.graves.look() {
                if hypot(q.x.get() - a.m.x(), q.z.get() - a.m.z()) < 50. {
                    self.g.fx.add(Fx::STAR, q.x.get() + self.g.rnd.next_gaussian() * 0.4, q.y.get() + 0.2 + self.g.rnd.next_double() * 0.8, q.z.get()
                        + self.g.rnd.next_gaussian() * 0.4, 0., 0.35, 0., 0.05, 2.2, 0xffc8d8ff_u32 as i32, 4., -0.05, 0.3);
                }
            }
        }
        self.journey(dt);
    }
    /// The hero lies there and everything they had is in the grave: the body only still looks dressed.
    pub fn laid(&self) -> bool { self.laid.get() }
    /// Waking up with nothing: no clothes, nothing in the hand.
    pub fn woke(&self) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if self.laid.get() {
            a.worn.fill(Ref::NULL);
            self.g.player.peek().limits();
        }
        self.laid.set(false);
    }
    pub fn bury(&self) {
        if self.g.creative.get() { return; }
        let p: Ref<Player> = self.g.player.get();
        let a: Ref<Actor> = p.a.clone();
        let mut any: bool = false;
        self.g.menu.drop_();
        // what the cursor, the pot or the enchanter still held
        for s in p.bag.s.slice() { any |= !s.is_null(); }
        for w in a.worn.slice() { any |= !w.is_null(); }
        for s in p.trinkets.s.slice() { any |= !s.is_null(); }
        if !any { return; }
        let q: Ref<Grave> = Grave::new();
        let y: f64 = self.g.world.peek().floor(a.m.x(), a.m.y() + 1.4, a.m.z());
        let bad: bool = y < 0. || a.m.y() - y > 5. || self.g.space.peek().medium(a.m.x(), a.m.y() + 0.3, a.m.z()) == 2 || self.g.space.peek().medium(a.m.x(), y
            + 0.3, a.m.z()) == 2;
        let mut at: Arr<f64> = if bad && !self.safe.peek().is_null() { self.safe.get() } else { arr![a.m.x(), if y < 0. { a.m.y() } else { y }, a.m.z()] };
        for i in 0_i32..8 {
            for o in self.graves.look() {
                if hypot(o.x.get() - at[0], o.z.get() - at[2]) < 1.2 && (o.y.get() - at[1]).abs() < 2. { at = arr![at[0] + 1.3, at[1], at[2] + 0.4]; }
            }
        }
        q.x.set(at[0]);
        q.y.set(at[1]);
        q.z.set(at[2]);
        q.exact.set(true);
        q.day.set(self.g.day.get());
        q.yaw.set(a.yaw());
        q.name.set(s!("Your tombstone"));
        let mut k: Ref<Mob> = Default::default();
        let who: Str = if self.killer.peek().is_null() { Str::NULL } else if self.killer.peek().bind_to(&mut k)
            && !k.name.peek().is_null() { k.name.get() } else { cat!("a ", Facts::pretty(self.killer.peek().kind.get()).to_lower_case()) };
        q.how.set(if who.is_null() { s!("Fell here") } else { cat!("Fell to ", who) });
        for i in 0..36 {
            q.bag.s.set(i, p.bag.s[i].clone());
            p.bag.s.set(i, Ref::NULL);
        }
        {
            let mut i: i32 = 0;
            while i < a.worn.len() {
                if !a.worn[i].is_null() { q.bag.s.set(36 + i, items::Stack::new_1(&a.worn[i])); }
                i += 1;
            }
        }
        for i in 0..Trinket::WORN {
            q.bag.s.set(36 + a.worn.len() + i, p.trinkets.s[i].clone());
            p.trinkets.s.set(i, Ref::NULL);
        }
        p.trinkets.changed();
        self.laid.set(true);
        p.bag.changes.add(1);
        let mut m: Ref<Mob> = Default::default();
        if self.killer.peek().bind_to(&mut m) && !m.road.peek().is_null() && m.road.peek().part.get() == road::Part::ROBBER {
            let mut best: i32 = -1;
            let mut v: f64 = 24.;
            for i in 0..36 {
                if !q.bag.s[i].is_null() {
                    let w: f64 = Shop::value(&q.bag.s[i]) * q.bag.s[i].n.get() as f64;
                    if w > v {
                        v = w;
                        best = i;
                    }
                }
            }
            if best >= 0 {
                q.kept.set(q.bag.s[best].clone());
                q.bag.s.set(best, Ref::NULL);
                q.thief.set(m.name.get());
            }
        }
        self.graves.add(q.clone());
        self.g.sound.at(&s!("break"), q.x.get(), q.y.get(), q.z.get(), 0.8, 0.5);
        for i in 0..24 { self.glitter(q.x.get(), q.y.get(), q.z.get(), 0.6, 0xffc8d8ff_u32 as i32); }
        self.killer.set(Ref::NULL);
        self.g.save();
    }
    /// Everything goes back to where it was in the bag; what does not fit any more stays.
    pub fn open(&self, q: &Ref<Grave>) {
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        let mut n: i32 = 0;
        for i in 0..36 {
            if !q.bag.s[i].is_null() && b.s[i].is_null() {
                b.s.set(i, q.bag.s[i].clone());
                q.bag.s.set(i, Ref::NULL);
                n += 1;
            }
        }
        let mut left: bool = false;
        let me: Ref<Actor> = self.g.player.peek().a.clone();
        {
            let mut i: i32 = 0;
            while i < me.worn.len() {
                if !q.bag.s[36 + i].is_null() && me.worn[i].is_null() {
                    me.worn.set(i, q.bag.s[36 + i].wear.get());
                    q.bag.s.set(36 + i, Ref::NULL);
                    n += 1;
                    self.g.player.peek().dressed();
                }
                i += 1;
            }
        }
        let tr: Ref<trinket::Set> = self.g.player.peek().trinkets.clone();
        for i in 0..Trinket::WORN {
            let t: Ref<items::Stack> = q.bag.s[36 + me.worn.len() + i].clone();
            if !t.is_null() && tr.s[i].is_null() && !tr.has(Trinket::of(t.id.get())) {
                tr.s.set(i, t.clone());
                q.bag.s.set(36 + me.worn.len() + i, Ref::NULL);
                n += 1;
                tr.changed();
            }
        }
        {
            let mut i: i32 = 0;
            while i < q.bag.s.len() {
                if !q.bag.s[i].is_null() {
                    let over: i32 = b.add(&q.bag.s[i].clone());
                    if over <= 0 {
                        q.bag.s.set(i, Ref::NULL);
                        n += 1;
                    } else {
                        q.bag.s[i].n.set(over);
                        left = true;
                    }
                }
                i += 1;
            }
        }
        if left {
            if n > 0 || q.age.get() > 1e4 { self.g.toast(&s!("Your bag is full. The rest stays here")); }
            q.age.set(2.);
            return;
        }
        self.graves.remove(q);
        self.g.sound.ui(&s!("goal"), 0.7, 1.);
        self.g.hud.word(&s!("Everything is yours again"));
        self.g.player.peek().a.feel(face::Feel::GLAD, 3.);
        self.g.goal(&s!("grave"));
        for i in 0..60 {
            self.glitter(q.x.get(), q.y.get(), q.z.get(), 0.8, if i % 3 == 0 { 0xffffffff_u32 as i32 } else { 0xffb9c8ff_u32 as i32 });
        }
        self.g.fx.burst(Fx::CHUNK, 14, q.x.get(), q.y.get() + 0.5, q.z.get(), 0.3, 2.4, 0.08, 1., 0xff9aa0a8_u32 as i32, 0., 9.);
        if !q.kept.peek().is_null() { self.g.toast(&cat!(q.thief.get(), " still has your ", q.kept.peek().name())); }
    }
    /// The headstone.
    pub fn stone(s: &Ref<Shape>) {
        s.paint(Sculpt::STONE, 0x7d858c).box_(0., 0.06, 0.10, 0.46, 0.06, 0.34).paint(Sculpt::STONE, 0xa4adb4).box_(0., 0.48, 0., 0.33, 0.38, 0.085);
        for i in 0..22 {
            let t: f64 = (i as f64 + 0.5) / 22.;
            let h: f64 = 0.33 * t.acos().sin();
            s.box_(0., 0.86 + t * 0.33, 0., h, 0.33_f64 / 44. + 0.001, 0.085);
        }
        s.paint(Sculpt::STONE, 0x8b949c).box_(0., 0.30, 0.09, 0.26, 0.012, 0.008).box_(0., 0.24, 0.09, 0.20, 0.012, 0.008).box_(0., 0.18, 0.09, 0.23, 0.012,
            0.008);
        s.paint(Sculpt::GLOW, 0xa8c4ff).glow(0.7);
        let star: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
        for k in 0..4 {
            let a: f64 = k as f64 * PI / 2.;
            s.bar(4, &arr![0., 0.74, 0.088, 0.030, a.sin() * 0.17, 0.74 + a.cos() * 0.17, 0.088, 0.004]);
        }
        s.glow(0.);
        s.paint(Sculpt::HAIR, 0x5c8a45);
        for i in 0..11 {
            let x: f64 = -0.42 + i as f64 * 0.084;
            s.bar(4, &arr![x, 0.10, 0.40, 0.012, x + 0.03 * (i as f64 * 2.3).sin(), 0.24 + 0.06 * (i as f64 * 1.7).sin(), 0.42, 0.002]);
        }
        s.paint(Sculpt::CLOTH, 0xf4f0ff).gem(-0.24, 0.24, 0.36, 0.05).gem(-0.12, 0.20, 0.40, 0.04).paint(Sculpt::CLOTH, 0xffd45a).gem(-0.24, 0.27, 0.38, 0.02);
    }
    pub fn draw(&self) {
        for q in self.graves.look() {
            let x: f64 = q.x.get() - self.g.cam.x.get();
            let y: f64 = q.y.get() - self.g.cam.y.get();
            let z: f64 = q.z.get() - self.g.cam.z.get();
            if x * x + y * y + z * z > (200 * 200) as f64 { continue; }
            let up: f64 = min(1., q.age.get() * 1.6);
            self.g.gear.hold(&self.g.gear.grave(), x, y - (1. - up) * (1. - up) * 1.1, z, &Q::axis(0., 1., 0., q.yaw.get()), 1.15, 0.);
            self.g.light(q.x.get(), q.y.get() + 1., q.z.get(), 0.35, 0.5, 0.95, 7.);
        }
    }
    /// On the way right now: nothing can happen to the hero, and no key does anything.
    pub fn away(&self) -> bool { !self.trip.peek().is_null() }
    pub fn unseen(&self) -> bool {
        !self.trip.peek().is_null() && (if self.trip.peek().step.get() == 0 { self.trip.peek().t.get() > 1.05 } else { self.trip.peek().step.get() == 1
            || self.trip.peek().t.get() < 0.25 })
    }
    /// Why the hero cannot leave now, or null.
    pub fn held(&self) -> Str {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if a.dead() || !self.trip.peek().is_null() { return s!("Not now"); }
        for m in self.g.mobs.look() {
            if m.foe() && !m.dead() && m.target() == a && m.dist(&a) < 30. { return s!("Not while somebody is after you"); }
        }
        if a.m.ground() || !self.g.player.peek().boat.peek().is_null() || self.g.fly.get()
            || a.m.wet() > 0.3 { Str::NULL } else { s!("Stand on something first") }
    }
    /// Sets off. Returns false, with a word about why, when the hero has to stay.
    pub fn go(&self, m: &Ref<Mark>) -> bool {
        let s: Str = self.held();
        if !s.is_null() {
            self.g.toast(&s);
            return false;
        }
        self.trip.set(Trip::new());
        self.trip.peek().to.set(m.clone());
        self.g.player.peek().boat.set(Ref::NULL);
        self.g.player.peek().a.act(Gesture::CHEER);
        self.g.sound.ui(&s!("glitter"), 0.5, 1.25);
        self.g.goal(&s!("travel"));
        true
    }
    pub fn go_5(&self, name: &Str, x: f64, y: f64, z: f64, exact: bool) -> bool {
        let m: Ref<Mark> = Mark::new();
        m.name.set(name.clone());
        m.x.set(x);
        m.y.set(y);
        m.z.set(z);
        m.exact.set(exact);
        m.color.set(1);
        self.go(&m)
    }
    pub fn glitter(&self, x: f64, y: f64, z: f64, r: f64, c: i32) {
        let a: f64 = self.g.rnd.next_double() * 6.283;
        let q: f64 = r * self.g.rnd.next_double().sqrt();
        self.g.fx.add(if self.g.rnd.next_int_below(3) == 0 { Fx::SPARK } else { Fx::STAR }, x + a.sin() * q, y + self.g.rnd.next_double() * 1.7, z
            + a.cos() * q, a.sin() * 0.5, 0.5 + self.g.rnd.next_double() * 1.4, a.cos() * 0.5, 0.05 + self.g.rnd.next_double() * 0.07, 0.8
            + self.g.rnd.next_double() * 1.1, c, 6., 0.35, 0.6);
    }
    pub fn journey(&self, dt: f64) {
        let t: Ref<Trip> = self.trip.get();
        if t.is_null() { return; }
        t.t.add(dt);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let c: i32 = t.to.peek().argb();
        a.m.set_vx(a.m.set_vz(0.));
        if t.step.get() == 0 {
            // two bands of light wind up around the hero
            for k in 0..2 {
                let w: f64 = t.t.get() * 9. + k as f64 * PI;
                let h: f64 = 1.9 * (t.t.get() * 1.4 % 1.);
                let r: f64 = 0.75 - 0.25 * t.t.get();
                self.g.fx.add(Fx::STAR, a.m.x() + w.sin() * r, a.m.y() + h, a.m.z() + w.cos() * r, 0., 0.25, 0., 0.10, 0.8,
                    if k == 0 { c } else { 0xffffffff_u32 as i32 }, 7., 0., 0.4);
            }
            if t.t.get() > 0.5 {
                for i in 0..3 { self.glitter(a.m.x(), a.m.y(), a.m.z(), 0.45, if i == 0 { 0xffffffff_u32 as i32 } else { c }); }
            }
            self.g.light(a.m.x(), a.m.y() + 1., a.m.z(), 1.2 * t.t.get(), 1.3 * t.t.get(), 1.8 * t.t.get(), 10.);
            if t.t.get() > 1.05 && t.at.peek().is_null() {
                t.at.set(arr![a.m.x(), a.m.y(), a.m.z()]);
                for i in 0..70 { self.glitter(a.m.x(), a.m.y(), a.m.z(), 0.5, if i % 3 == 0 { 0xffffffff_u32 as i32 } else { c }); }
                self.g.fx.upright(&s!("Teleport"), a.m.x(), a.m.y() + 1.1, a.m.z(), 1.4, 0.8, c, 5.);
                self.g.sound.at(&s!("glitter"), a.m.x(), a.m.y(), a.m.z(), 1., 1.2);
            }
            if t.t.get() > 1.6 {
                t.step.set(1);
                t.t.set(0.);
                a.m.set_x(t.to.peek().x.get());
                a.m.set_z(t.to.peek().z.get());
                a.m.set_y(if t.to.peek().exact.get() { t.to.peek().y.get() + 0.06 } else {
                    max(self.g.world.peek().main.column(t.to.peek().x.get(), t.to.peek().z.get(), &gen_::Col::new()).h.get(), Blocks::SEA as f64) + 2.
                });
                a.m.set_vy(0.);
                a.m.set_fell(0.);
                self.g.cam.x.set(a.m.x());
                self.g.cam.y.set(a.m.y() + 2.);
                self.g.cam.z.set(a.m.z());
                self.g.pets(&a);
                self.g.R.cut();
            }
        } else if t.step.get() == 1 {
            // waits in the light until the land is there
            a.m.set_vy(0.);
            a.m.set_fell(0.);
            let mut ready: bool = true;
            for i in -1..=1 {
                for k in -1..=1 {
                    ready &= self.g.world.peek().ready(t.to.peek().x.get() + (i * 24) as f64, t.to.peek().z.get() + (k * 24) as f64);
                }
            }
            a.m.set_y(if t.to.peek().exact.get() { t.to.peek().y.get() + 0.06 } else { a.m.y() });
            if !ready && t.t.get() < 20. || t.t.get() < 0.35 { return; }
            let mut y: f64 = if t.to.peek().exact.get() { t.to.peek().y.get() } else { self.g.world.peek().floor(t.to.peek().x.get(), (Blocks::H - 6) as f64,
                t.to.peek().z.get()) };
            if t.to.peek().exact.get() {
                let f: f64 = self.g.world.peek().floor(t.to.peek().x.get(), t.to.peek().y.get() + 1.2, t.to.peek().z.get());
                if f >= 0. && (f - t.to.peek().y.get()).abs() < 6. { y = f; }
                {
                    let mut i: i32 = 0;
                    while i < 40 && (self.g.world.peek().solid_at(t.to.peek().x.get(), y + 0.4, t.to.peek().z.get())
                        || self.g.world.peek().solid_at(t.to.peek().x.get(), y + 1.4, t.to.peek().z.get())) {
                        y += 1.;
                        i += 1;
                    }
                }
            }
            a.m.set_y(max(y, 1.) + 0.06);
            self.g.cam.y.set(a.m.y() + 2.);
            self.g.R.cut();
            t.step.set(2);
            t.t.set(0.);
            self.g.sound.at(&s!("glitter"), a.m.x(), a.m.y(), a.m.z(), 1., 0.9);
        } else {
            a.m.set_fell(0.);
            let n: i32 = if t.t.get() < 0.35 { 9 } else if t.t.get() < 0.9 { 2 } else { 0 };
            for i in 0..n {
                self.glitter(a.m.x(), a.m.y(), a.m.z(), 0.4 + t.t.get() * 1.6, if i % 3 == 0 { 0xffffffff_u32 as i32 } else { c });
            }
            self.g.light(a.m.x(), a.m.y() + 1., a.m.z(), 1.6 * (1.2 - t.t.get()), 1.7 * (1.2 - t.t.get()), 2.2 * (1.2 - t.t.get()), 11.);
            if t.t.get() > 1.2 {
                self.trip.set(Ref::NULL);
                self.g.toast(t.to.peek().name.peek());
            }
        }
    }
    /// How white the picture is, from 0 to 1.
    pub fn veil(&self) -> f32 {
        let t: Ref<Trip> = self.trip.get();
        if t.is_null() { 0. } else {
            (if t.step.get() == 0 { max(0., (t.t.get() - 1.1) / 0.5) } else if t.step.get() == 1 { 1. } else { max(0., 1. - t.t.get() / 0.7) }) as f32
        }
    }
    // ------------------------------------------------------------ on the screen
    /// Signs in the world for the goal, tombstones and marks that are not too far away.
    pub fn signs(&self, h: &Ref<Hud>) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if !self.g.mark.peek().is_null() {
            let c: Ref<gen_::Col> = self.goal_col.clone();
            if self.goal_x.get() != self.g.mark.peek()[0] || self.goal_z.get() != self.g.mark.peek()[1] {
                self.goal_x.set(self.g.mark.peek()[0]);
                self.goal_z.set(self.g.mark.peek()[1]);
                self.g.world.peek().main.column(self.goal_x.get(), self.goal_z.get(), &c);
            }
            self.sign(h, self.goal_x.get(), max(c.h.get(), Blocks::SEA as f64) + 3., self.goal_z.get(), &s!("Goal"), 0xffff8a30_u32 as i32, true);
        }
        for m in self.own.iter() {
            if hypot(m.x.get() - a.m.x(), m.z.get() - a.m.z()) < 900. { self.sign(h, m.x.get(), m.y.get() + 2.4, m.z.get(), &m.name.get(), m.argb(), false); }
        }
        for q in self.graves.iter() { self.sign(h, q.x.get(), q.y.get() + 2., q.z.get(), &q.name.get(), q.argb(), true); }
    }
    pub fn sign(&self, h: &Ref<Hud>, x: f64, y: f64, z: f64, name: &Str, c: i32, always: bool) {
        let d: f64 = (Actor::sq(x - self.g.player.peek().a.m.x()) + Actor::sq(z - self.g.player.peek().a.m.z())
            + Actor::sq(y - self.g.player.peek().a.m.y())).sqrt();
        if d < 5. { return; }
        let s: Arr<f32> = h.project(x, y, z);
        let W: f32 = h.w();
        let H: f32 = h.high();
        let mut px: f32 = s[0];
        let mut py: f32 = s[1];
        let out: bool = (s[2] as f64) < 0.3 || px < 60. || py < 60. || px > W - 60. || py > H - 60.;
        if out && !always { return; }
        if out {
            let w: f64 = Actor::wrap((x - self.g.cam.x.get()).atan2(-(z - self.g.cam.z.get())) - self.g.cam.yaw.get());
            px = ((W / 2.) as f64 + max(-1., min(1., w / 1.2)) * (W / 2. - 70.) as f64) as f32;
            py = max(130., min(H - 190., if (s[2] as f64) < 0.3 { H * 0.5 } else { py }));
        }
        let mid: f32 = min(1., hypot((px - W / 2.) as f64, (py - H / 2.) as f64) / 130.) as f32;
        let k: f32 = if d > 200. { 0.8 } else { 1. };
        h.sign(px, py, 9. * k, c, 0.35 + 0.6 * mid);
        let near: bool = hypot((px - W / 2.) as f64, (py - H / 2.) as f64) < 170.;
        h.small(&cat!(if near { cat!(name, "  ") } else { s!("") }, Hud::far(d)), px, py + 26., if near { 0.95 } else { 0.7 });
    }
    // ------------------------------------------------------------ keeping it
    pub fn write(&self, o: &Output) {
        o.write_int(self.own.size());
        for m in self.own.look() { Marks::put(o, m); }
        o.write_int(self.graves.size());
        for q in self.graves.look() {
            Marks::put(o, q.up_to::<Mark>());
            o.write_int(q.day.get());
            o.write_utf(&q.how.get());
            o.write_double(q.yaw.get());
            q.bag.write(o);
            o.write_utf(&q.thief.get());
            let k: Ref<Bag> = Bag::new(1);
            k.s.set(0, q.kept.get());
            k.write(o);
        }
    }
    pub fn read(&self, i: &Input) {
        self.clear();
        let mut n: i32 = i.read_int();
        for k in 0..n { self.own.add(Marks::get(i, &Mark::new())); }
        n = i.read_int();
        for k in 0..n {
            let q: Ref<Grave> = Marks::get(i, &Grave::new());
            q.day.set(i.read_int());
            q.how.set(i.read_utf());
            q.yaw.set(i.read_double());
            q.bag.read_into(i);
            q.thief.set(i.read_utf());
            let b: Ref<Bag> = Bag::new(1);
            b.read_into(i);
            q.kept.set(b.s[0].clone());
            q.age.set(9.);
            self.graves.add(q.clone());
        }
    }
    pub fn put(o: &Output, m: &Ref<Mark>) {
        o.write_utf(&m.name.get());
        o.write_double(m.x.get());
        o.write_double(m.y.get());
        o.write_double(m.z.get());
        o.write_int(m.color.get());
        o.write_boolean(m.exact.get());
    }
    fn get<T>(i: &Input, m: &Ref<T>) -> Ref<T> {
        {
            let m = m.up_to::<Mark>(); m.name.set(i.read_utf()); m.x.set(i.read_double()); m.y.set(i.read_double()); m.z.set(i.read_double()); m.color.set(i.read_int()); m.exact.set(i.read_boolean());
        }
        m.clone()
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Mark {
    pub name: Var<Str>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub color: Var<i32>,
    /// Set standing there, so the height is exact, for example in a cave.
    pub exact: Var<bool>,
}
impl rt::Obj for Mark {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 303, name: "hp.Marks$Mark", above: &[] };
}
#[allow(dead_code)]
impl Mark {
    pub fn new() -> Ref<Mark> {
        let it = Ref::<Mark>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.name.set(s!("")); }
    pub fn argb(&self) -> i32 {
        if let Some(it) = rt::shared::under::<_, Grave>(self) { return it.argb_own(); }
        self.argb_own()
    }
    /// `argb` as `Mark` does it.
    pub fn argb_own(&self) -> i32 { Marks::st().COLORS[floor_mod(self.color.get(), Marks::st().COLORS.len())] }
}

#[derive(Default)]
#[repr(C)]
pub struct Grave {
    pub base: Mark,
    /// The bag, then what was worn.
    pub bag: Fin<Ref<Bag>>,
    pub day: Var<i32>,
    pub how: Var<Str>,
    pub yaw: Var<f64>,
    pub age: Var<f64>,
    /// What a robber kept, or null, and the name they go by.
    pub kept: Var<Ref<items::Stack>>,
    pub thief: Var<Str>,
    pub haunted: Var<bool>,
}
impl std::ops::Deref for Grave { type Target = Mark; #[inline] fn deref(&self) -> &Mark { &self.base } }
impl rt::Obj for Grave {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 304, name: "hp.Marks$Grave", above: &[303] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::Obj::trace_(&self.base, to);
        rt::cycles::see(&self.bag, to);
        rt::cycles::see(&self.kept, to);
    }
}
#[allow(dead_code)]
impl Grave {
    #[inline]
    pub fn sup(&self) -> &Mark { &self.base }
    pub fn new() -> Ref<Grave> {
        let it = Ref::<Grave>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.base.construct();
        Fin::init(&self.bag, Bag::new(36 + wear::Slot::values().len() + Trinket::WORN));
        self.how.set(s!(""));
        self.thief.set(s!(""));
    }
    pub fn argb_own(&self) -> i32 { 0xffb9c8ff_u32 as i32 }
}

// ------------------------------------------------------------ travelling in a cloud of glitter
#[derive(Default)]
#[repr(C)]
pub struct Trip {
    pub to: Var<Ref<Mark>>,
    pub t: Var<f64>,
    pub step: Var<i32>,
    pub at: Var<Arr<f64>>,
}
impl rt::Obj for Trip {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 305, name: "hp.Marks$Trip", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.to, to);
        rt::cycles::see(&self.at, to);
    }
}
#[allow(dead_code)]
impl Trip {
    pub fn new() -> Ref<Trip> {
        let it = Ref::<Trip>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

