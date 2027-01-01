#[allow(unused_imports)]
use crate::prelude::*;
use super::wraith::{self, Wraith};
use std::cell::RefCell;

/// The guardian who is bound to the hero by a card: a glowing, half transparent figure that rises in battle and acts by itself.
/// One stands by the hero at a time. Everyone of them was somebody once, see TALES.
#[derive(Default)]
#[repr(C)]
pub struct Spirit {
    pub g: Fin<Ref<Game>>,
    pub p: Fin<Ref<Perks>>,
    pub rnd: Fin<Random>,
    pub body: Var<Ref<Actor>>,
    /// The six Veil guardians' skins, and the one who is here with its bones.
    pub apparitions: Fin<Arr<Ref<bodies::Mesh>>>,
    pub wraith: RefCell<Option<Wraith>>,
    /// Seconds since a Veil guardian began to strike, or below 0.
    pub swing: Var<f64>,
    /// Turns a Veil guardian towards the camera for the pictures of Play guardians.
    #[cfg(feature = "tests")]
    pub shown_from: Var<f64>,
    pub kind: Var<Perk>,
    pub show: Var<f64>,
    pub stay: Var<f64>,
    pub wait: Var<f64>,
    pub act: Var<f64>,
    pub gx: Var<f64>,
    pub gy: Var<f64>,
    pub gz: Var<f64>,
    pub face: Var<f64>,
    pub mist: Var<f64>,
    pub struck: Var<bool>,
    pub foe: Var<Ref<Mob>>,
    pub hits: Var<i32>,
    pub hit_t: Var<f64>,
    pub run: Fin<Arr<f64>>,
    pub arms: Fin<List<Arr<f64>>>,
    pub passed: Fin<Set<Ref<Mob>>>,
}
impl rt::Obj for Spirit {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 384, name: "hp.Spirit", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.body, to);
        rt::cycles::see(&self.apparitions, to);
        rt::cycles::see(&self.kind, to);
        rt::cycles::see(&self.foe, to);
        rt::cycles::see(&self.run, to);
        rt::cycles::see(&self.arms, to);
        rt::cycles::see(&self.passed, to);
    }
}
/// What all of `Spirit` share.
#[derive(Default)]
pub struct SpiritStatics {
    pub COLORS: Fin<Arr<i32>>,
    /// What people say about them, for the hero's notes.
    pub TALES: Fin<Map<Perk, Str>>,
}
static SPIRIT_STATICS: rt::shared::Statics<SpiritStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Spirit {
    #[inline]
    pub fn st() -> &'static SpiritStatics { SPIRIT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SpiritStatics) {
        Fin::init(&st.COLORS, arr![0xffffa05c_u32 as i32, 0xffd0a8ff_u32 as i32, 0xff8cf0a8_u32 as i32, 0xffff8c4a_u32 as i32, 0xffff8ab4_u32 as i32,
            0xff7cc4ff_u32 as i32]);
        Fin::init(&st.TALES, Map::of([(Perk::STAG, s!("He was the oldest stag of a wood that burned in a single night. He stood between the fire and the herd until they had all crossed the river.")), (Perk::VEILED, s!("Sister Veil kept the lamp of a mountain hospice for forty winters. Nobody who slept under her roof was ever harmed.")), (Perk::MARROW, s!("Marrow never missed, and never forgave himself for the one shot he should not have fired. He is making up for it.")), (Perk::ANVIL, s!("Kolvar forged a hammer too heavy for any living hand. When raiders came to his town he lifted it once.")), (Perk::HANDS, s!("A hundred masons raised the first wall of the first town. What they built stands no more, but the hands remember working together.")), (Perk::QUIET_HOUR, s!("It is told that one hour was left over when the days were made. It has wandered since, looking for someone who needs it.")),
            (Perk::VARG_OF_THE_FJORD, s!("Varg froze the fjord with his last battle cry. The children of the village crossed on foot before the longships came.")),
            (Perk::THE_HOLLOW_PRIOR, s!("He nursed the plague ward alone. On the morning the last patient woke, his robe lay empty beside the bell.")),
            (Perk::QUEEN_OF_THORNS, s!("Where her crown fell, a hedge grew over the graves of an entire court. Every spring the thorns remember their names.")),
            (Perk::THE_SUN_JACKAL, s!("Once a guide to the dead, he stole an ember from the sun to light the road back.")),
            (Perk::THE_DROWNED_KING, s!("When the tide broke the city gates he gave his last breath to the sea. It still answers his summons.")),
            (Perk::THE_RED_ORACLE, s!("She traded two eyes for one glimpse of the end. Now she sees the instant a life begins to fray."))]).copy_sorted());
    }
    pub fn new(g: &Ref<Game>, p: &Ref<Perks>) -> Ref<Spirit> {
        let it = Ref::<Spirit>::alloc(); it.construct(g, p); it
    }
    pub fn construct(&self, g: &Ref<Game>, p: &Ref<Perks>) {
        Fin::init(&self.rnd, Random::fresh());
        self.act.set(-1.);
        self.swing.set(-1.);
        Fin::init(&self.apparitions, Arr::new(6));
        Fin::init(&self.run, Arr::<f64>::new(4));
        Fin::init(&self.arms, List::new());
        Fin::init(&self.passed, Set::new());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.p, p.clone());
    }
    fn apparition(k: Perk) -> Option<(i32, Str, i32)> {
        Some(match k {
            Perk::VARG_OF_THE_FJORD => (0, s!("wraithvarg"), 0x78bdff),
            Perk::THE_HOLLOW_PRIOR => (1, s!("wraithprior"), 0xb89aff),
            Perk::QUEEN_OF_THORNS => (2, s!("wraiththornqueen"), 0x77ef96),
            Perk::THE_SUN_JACKAL => (3, s!("wraithjackal"), 0xffc255),
            Perk::THE_DROWNED_KING => (4, s!("wraithdrowned"), 0x40e2dc),
            Perk::THE_RED_ORACLE => (5, s!("wraithoracle"), 0xff4057),
            _ => return None,
        })
    }
    fn invoke(&self, k: Perk) {
        let o = self.enemy(13.);
        if o.is_null() || !o.fair() { return; }
        let h = self.p.me_();
        let (x,y,z) = (o.m.x(), o.m.y()+0.65, o.m.z());
        let color = Self::color(k);
        let b = self.body.get();
        let from = match &*self.wraith.borrow() {
            Some(w) if self.shown() => w.palm(true, [b.m.x(), b.m.y(), b.m.z()], b.yaw()),
            _ => [self.gx.get(), self.gy.get()+1.1, self.gz.get()],
        };
        self.p.line(from[0], from[1], from[2], x,y,z,color,0.045,0.28);
        let (delay, damage) = match k {
            Perk::VARG_OF_THE_FJORD => {
                o.set_frozen(max(o.frozen(),2.));
                self.p.shock(x,y,z,4.,6.,5.,1.8,&o,color);
                (7.,8.)
            }
            Perk::THE_HOLLOW_PRIOR => {
                self.p.heal(3.);
                h.set_poison(0.);
                self.p.line(x,y,z,h.m.x(),h.m.y()+1.,h.m.z(),color,0.035,0.38);
                (8.,6.)
            }
            Perk::QUEEN_OF_THORNS => {
                o.set_poison(max(o.poison(),3.));
                o.set_bleeding(max(o.bleeding(),3.));
                o.stagger(0.65);
                (6.,5.)
            }
            Perk::THE_SUN_JACKAL => {
                o.set_burning(max(o.burning(),3.));
                let q = self.p.closest(x,y,z,7.,&o);
                if !q.is_null() {
                    self.p.line(x,y,z,q.m.x(),q.m.y()+0.7,q.m.z(),color,0.05,0.22);
                    self.p.hurt(&q,5.,q.m.x()-x,q.m.z()-z,2.,0.,0);
                }
                (5.,6.)
            }
            Perk::THE_DROWNED_KING => {
                self.p.shock(x,y,z,6.,5.,-7.,1.,&o,color);
                o.set_burning(0.);
                (7.,9.)
            }
            Perk::THE_RED_ORACLE => (6., if o.hp() < o.max()/3. { 21. } else { 7. }),
            _ => return,
        };
        self.wait.set(delay);
        self.stay.set(1.65);
        self.p.hurt(&o,damage,x-h.m.x(),z-h.m.z(),0.,0.,0);
    }
    pub fn color(k: Perk) -> i32 {
        if let Some((_,_,c)) = Self::apparition(k) { return c | 0xff000000u32 as i32; }
        Spirit::st().COLORS[k.ordinal() - Perk::STAG.ordinal()]
    }
    /// Seconds until this one acts again.
    pub fn waits(&self) -> f64 { max(0., self.wait.get()) }
    pub fn shown(&self) -> bool { self.show.get() > 0.1 }
    pub fn body(&self) -> Ref<Actor> { self.body.get() }
    /// Shows itself for a moment.
    pub fn greet(&self) { self.stay.set(4.); }
    /// The bodies they remember having.
    pub fn make(&self, k: Perk) -> Ref<Actor> {
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        let b: Ref<Actor> = Actor::new(&self.g, if k == Perk::STAG { actor::Kind::DEER } else if k == Perk::MARROW { actor::Kind::BONELING } else { actor::Kind::FOLK }, h.m.x(), h.m.y(), h.m.z());
        if let Some((i,name,_)) = Self::apparition(k) {
            if self.apparitions[i].is_null() && Models::has(&name) {
                self.apparitions.set(i, Wraith::mesh(&name));
            }
            b.ghost.set((8+i) as f32);
            b.set_vis(0.);
            *self.wraith.borrow_mut() = if self.apparitions[i].is_null() { None } else { Wraith::new(i as usize, &name) };
            if self.wraith.borrow().is_some() { return b; }
        }
        b.ghost.set((2 + k.ordinal() - Perk::STAG.ordinal()) as f32);
        b.set_vis(0.);
        let w: Ref<Person> = Person::new();
        match k {
            Perk::STAG => { b.set_scale(1.35); }
            Perk::MARROW => {
                b.set_scale(1.12);
                b.set_size(1.);
                b.hold(&items::Tool::new(items::Type::RIFLE, 2, 1, 0));
            }
            Perk::VEILED => {
                b.model(&self.g.cast.get(&s!("folk3")));
                w.hair.set(6);
                w.hair_color.set(0xe8e6ec);
                w.lashes.set(2);
                b.wear.set(arr![s!("hood")]);
                b.set_scale(1.25);
            }
            Perk::ANVIL => {
                b.model(&self.g.cast.get(&s!("folk0")));
                w.beard.set(4);
                w.hair.set(0);
                w.hair_color.set(0xe8e6ec);
                w.brows.set(14);
                b.set_scale(1.75);
                b.set_size(1.45);
                b.hold(&items::Tool::new(items::Type::HAMMER, 3, 2, 0));
            }
            Perk::HANDS => {
                b.model(&self.g.cast.get(&s!("folk2")));
                w.hair.set(3);
                w.brows.set(12);
                b.set_scale(1.45);
                b.set_size(1.2);
            }
            _ => {
                b.model(&self.g.cast.get(&s!("folk4")));
                w.beard.set(5);
                w.hair.set(8);
                w.hair_color.set(0xe8e6ec);
                b.wear.set(arr![s!("hood")]);
                b.set_scale(1.5);
            }
        }
        if k != Perk::STAG && k != Perk::MARROW {
            b.person.set(w.clone());
            w.looks(&b.looks);
            b.tint_a.set(b.tint_b.put(0xe8ecf4));
        }
        if !b.f.peek().is_null() {
            b.f.peek().max_stamina.set(b.f.peek().stamina.put(1000.));
            b.set_mask(b.mask() & 63);
            // they fade out below the waist
        }
        b
    }
    pub fn update(&self, dt: f64) {
        let k: Perk = self.p.guardian.get();
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        if k.is_null() { return; }
        if k != self.kind.get() || self.body.peek().is_null() {
            self.kind.set(k);
            self.body.set(self.make(k));
            self.wait.set(1.);
            self.act.set(-1.);
            self.swing.set(-1.);
            self.hits.set(0);
            self.arms.clear();
            self.show.set(0.);
            self.stay.set(4.);
            self.rest(&h);
            self.body.peek().m.set_x(self.gx.get());
            self.body.peek().m.set_y(self.gy.get());
            self.body.peek().m.set_z(self.gz.get());
        }
        self.wait.sub(dt);
        self.stay.sub(dt);
        self.hit_t.sub(dt);
        if !self.foe.peek().is_null() && self.foe.peek().dead() { self.foe.set(Ref::NULL); }
        let fight: bool = self.g.fighting();
        // A hidden first-person companion must still protect its owner.
        let veil: bool = Self::apparition(k).is_some();
        if veil { self.strike(k, fight, dt); }
        let want: f64 = if veil { if self.g.player.peek().first.get() { 0. } else if self.swing.get() >= 0. { 0.78 } else if fight || self.stay.get() > 0. { 0.68 } else { 0. } } else if self.act.get() >= 0. || self.hits.get() > 0 { 0.78 } else if self.g.player.peek().first.get() { 0. } else if fight { 0.42 } else if self.stay.get() > 0. { 0.62 } else { 0. };
        self.show.add((want - self.show.get()) * min(1., dt * (if self.act.get() >= 0. { 12 } else { 4 }) as f64));
        for i in (0..=self.arms.size() - 1).rev() {
            if self.arms.at(i).put(3, self.arms.at(i)[3] + dt * 6.) > 1. { self.arms.remove_at(i); }
        }
        if self.show.get() < 0.015 && want == 0. { return; }
        let b: Ref<Actor> = self.body.get();
        self.rest(&h);
        match self.kind.get() {
            Perk::ANVIL => { self.anvil(&b, &h, fight, dt); }
            Perk::MARROW => { self.marrow(&b, &h, fight); }
            Perk::STAG => { self.stag(&b, &h, fight, dt); }
            Perk::HANDS => { self.hands(&b, &h); }
            Perk::VEILED => { self.veil(&b, dt); }
            _ => {
                if self.act.get() >= 0. && self.act.put(self.act.get() + dt) > 3. { self.act.set(-1.); }
                if self.act.get() >= 0. { self.gy.add(0.5); }
            }
        }
        if let Some(w) = &*self.wraith.borrow() {
            // a blow carries it a step towards its foe
            let o = self.foe.get();
            if veil && self.swing.get() >= 0. && !o.is_null() {
                let (x, z) = (o.m.x() - self.gx.get(), o.m.z() - self.gz.get());
                let l = hypot(x, z).max(0.01);
                let s = w.step() * 0.9_f64.min((l - 0.8).max(0.));
                self.face.set(x.atan2(z));
                self.gx.add(x / l * s);
                self.gz.add(z / l * s);
            }
        }
        let mut q: f64 = 1. - (-dt * (if self.act.get() >= 0. || veil && self.swing.get() >= 0. { 16 } else { 6 }) as f64).exp();
        let ox: f64 = b.m.x();
        let oy: f64 = b.m.y();
        let oz: f64 = b.m.z();
        if (self.gx.get() - ox).abs() + (self.gz.get() - oz).abs() + (self.gy.get() - oy).abs() > 24. { q = 1.; }
        if self.kind.get() != Perk::STAG || self.act.get() < 0. {
            b.m.set_x(b.m.x() + (self.gx.get() - ox) * q);
            b.m.set_y(b.m.y() + (self.gy.get() - oy) * q);
            b.m.set_z(b.m.z() + (self.gz.get() - oz) * q);
            b.m.set_vx(b.m.set_vz(0.));
            b.set_yaw(Actor::wrap(b.yaw() + Actor::wrap(self.face.get() - b.yaw()) * min(1., dt * 12.)));
        }
        b.m.set_ground(true);
        b.m.set_vy(0.);
        b.set_vis(self.show.get());
        if !b.f.peek().is_null() { b.f.peek().stamina.set(1000.); }
        b.set_hurt(0.);
        if b.ghost.get() < 8. { b.animate(dt); } else if let Some(w) = &mut *self.wraith.borrow_mut() {
            let o = if self.foe.peek().is_null() && fight { self.enemy(13.) } else { self.foe.get() };
            let o = if fight && !o.is_null() { Some([o.m.x(), o.m.y(), o.m.z()]) } else { None };
            w.pose([b.m.x(), b.m.y(), b.m.z()], b.yaw(), self.swing.get(), o, dt);
        }
        let c: i32 = Spirit::color(self.kind.get());
        self.g.light(b.m.x(), b.m.y() + b.m.h() * 0.7, b.m.z(), (c >> 16 & 255) as f64 / 255. * self.show.get() * 1.3,
            (c >> 8 & 255) as f64 / 255. * self.show.get() * 1.3, (c & 255) as f64 / 255. * self.show.get() * 1.3, 7.);
        self.mist.set(self.mist.get() + dt * self.show.get() * (if self.kind.get() == Perk::STAG { 40 } else { 26 }) as f64 * b.scale());
        while self.mist.get() > 1. {
            self.mist.sub(1.);
            let a: f64 = self.rnd.next_double() * 6.283;
            let r: f64 = self.rnd.next_double() * 0.22 * b.scale();
            self.g.fx.add(Fx::PUFF, b.m.x() + a.sin() * r, b.m.y() + (if self.kind.get() == Perk::STAG { self.rnd.next_double() * 1.2 } else { 0.62
                + self.rnd.next_double() * 0.25 }) * b.scale(), b.m.z() + a.cos() * r, b.m.vx() * 0.1, -0.55, b.m.vz() * 0.1, 0.20 * b.scale(), 0.9,
                c & 0xffffff | 0x38000000, 2.2, -0.25, 0.);
            if self.rnd.next_int_below(5) == 0 {
                self.g.fx.add(Fx::STAR, b.m.x() + a.sin() * r * 2., b.m.y() + self.rnd.next_double() * b.scale() * 1.4, b.m.z() + a.cos() * r * 2., 0., 0.3,
                    0., 0.07, 1., c, 4., 0., 1.);
            }
        }
    }
    /// A Veil guardian draws back while its power returns, so that the blow lands at the moment it is ready.
    fn strike(&self, k: Perk, fight: bool, dt: f64) {
        if self.swing.get() < 0. {
            if fight && self.wait.get() <= wraith::WIND {
                let o = self.enemy(13.);
                if !o.is_null() && o.fair() {
                    self.foe.set(o);
                    self.swing.set(0.);
                    self.struck.set(false);
                }
            }
            return;
        }
        self.swing.add(dt);
        if !self.struck.get() && self.swing.get() >= wraith::WIND && self.wait.get() <= 0. {
            self.struck.set(true);
            if fight { self.invoke(k); }
        }
        if self.swing.get() > wraith::END { self.swing.set(-1.); }
    }
    /// The place at the hero's shoulder.
    pub fn rest(&self, h: &Ref<Actor>) {
        let y: f64 = self.g.player.peek().yaw.get();
        let fx: f64 = y.sin();
        let fz: f64 = -y.cos();
        let rx: f64 = y.cos();
        let rz: f64 = y.sin();
        let s: f64 = -1.15 * self.body.peek().scale().sqrt();
        let k: f64 = -0.55;
        self.gx.set(h.m.x() + fx * k + rx * s);
        self.gz.set(h.m.z() + fz * k + rz * s);
        self.gy.set(h.m.y() + 0.30 + 0.10 * (self.g.clock.get() * 1.7).sin());
        if self.kind.get() == Perk::STAG {
            self.gy.set(max(self.g.world.peek().floor(self.gx.get(), h.m.y() + 1.5, self.gz.get()), h.m.y() - 1.2));
        }
        self.face.set(fx.atan2(fz));
    }
    pub fn enemy(&self, mut r: f64) -> Ref<Mob> {
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        let mut best: Ref<Mob> = Ref::NULL;
        for o in self.g.mobs.look() {
            if o.engaged() && o.dist(&h) < r {
                r = o.dist(&h);
                best = o.clone();
            }
        }
        best
    }
    /// Kolvar: one blow of the hammer that nobody living could lift.
    pub fn anvil(&self, b: &Ref<Actor>, h: &Ref<Actor>, fight: bool, dt: f64) {
        if self.act.get() < 0. {
            if self.wait.get() <= 0. && fight && !self.foe.put(self.enemy(9.)).is_null() {
                self.act.set(0.);
                self.struck.set(false);
                b.f.peek().press(2);
                self.g.sound.at(&s!("bigswing"), b.m.x(), b.m.y() + 2., b.m.z(), 0.8, 0.5);
            }
            return;
        }
        self.act.add(dt);
        if !self.foe.peek().is_null() {
            let dx: f64 = self.foe.peek().m.x() - h.m.x();
            let dz: f64 = self.foe.peek().m.z() - h.m.z();
            let l: f64 = hypot(dx, dz) + 1e-6;
            let r: f64 = 1.9 + self.foe.peek().m.w();
            self.gx.set(self.foe.peek().m.x() - dx / l * r);
            self.gz.set(self.foe.peek().m.z() - dz / l * r);
            self.gy.set(self.foe.peek().m.y() + 0.1);
            self.face.set(dx.atan2(dz));
            self.run.set(0, self.foe.peek().m.x());
            self.run.set(1, self.foe.peek().m.y());
            self.run.set(2, self.foe.peek().m.z());
        }
        if !self.struck.get() && (self.act.get() > 0.3 && b.f.peek().live() || self.act.get() > 1.) {
            self.struck.set(true);
            let n: i32 = self.p.n(Perk::ANVIL);
            self.p.shock(self.run[0], self.run[1] + 0.5, self.run[2], 3.4, (18 * n) as f64, 7., 4.5, &Ref::NULL, Spirit::color(self.kind.get()));
            self.g.fx.burst(Fx::SPARK, 34, self.run[0], self.run[1] + 0.2, self.run[2], 0.4, 6., 0.10, 0.7, 0xffffb060_u32 as i32, 6., 8.);
            self.g.fx.burst(Fx::PUFF, 10, self.run[0], self.run[1] + 0.1, self.run[2], 1., 2., 0.7, 0.9, 0x90b0a088_u32 as i32, 0., 0.);
            self.g.sound.at(&s!("smash"), self.run[0], self.run[1], self.run[2], 1., 0.55);
            self.g.sound.at(&s!("clang"), self.run[0], self.run[1], self.run[2], 0.8, 0.5);
            self.g.shake(0.6);
        }
        if self.act.get() > 1.5 {
            self.act.set(-1.);
            self.wait.set(7.);
            self.foe.set(Ref::NULL);
        }
    }
    /// Old Marrow: a careful shot at whoever attacks.
    pub fn marrow(&self, b: &Ref<Actor>, h: &Ref<Actor>, fight: bool) {
        b.f.peek().aiming.set(false);
        if !fight { return; }
        let o: Ref<Mob> = self.enemy(26.);
        if o.is_null() { return; }
        b.f.peek().aiming.set(true);
        let e: Arr<f64> = o.mid();
        let dx: f64 = e[0] - b.m.x();
        let dz: f64 = e[2] - b.m.z();
        let dy: f64 = e[1] - b.m.y() - 1.42 * b.scale();
        self.face.set(dx.atan2(dz));
        b.f.peek().aim_yaw.set(0.);
        b.f.peek().aim_pitch.set(dy.atan2(hypot(dx, dz)));
        if self.wait.get() > 0. || Actor::wrap(self.face.get() - b.yaw()).abs() > 0.25 { return; }
        let q: Arr<f64> = b.muzzle.clone();
        let x: f64 = e[0] - q[0];
        let y: f64 = e[1] - q[1];
        let z: f64 = e[2] - q[2];
        let l: f64 = (x * x + y * y + z * z).sqrt() + 1e-6;
        if !self.g.space.peek().ray(q[0], q[1], q[2], x / l, y / l, z / l, l - o.m.w(), false).is_null() {
            self.wait.set(0.4);
            return;
        }
        self.wait.set(1.7);
        b.f.peek().shot(0.05);
        self.p.line(q[0], q[1], q[2], e[0], e[1], e[2], Spirit::color(self.kind.get()), 0.035, 0.16);
        self.p.hurt(&o, (5 * self.p.n(Perk::MARROW)) as f64, x, z, 1.2, 0., 0);
        self.g.fx.add(Fx::STAR, q[0], q[1], q[2], 0., 0., 0., 0.34, 0.1, Spirit::color(self.kind.get()), 6., 0., 0.);
        self.g.fx.burst(Fx::STAR, 8, e[0], e[1], e[2], 0.1, 2., 0.12, 0.4, Spirit::color(self.kind.get()), 5., 0.);
        self.g.sound.at(&s!("shot_rifle"), q[0], q[1], q[2], 0.45, 1.45);
    }
    /// The Ashen Stag: one long charge straight through everybody.
    pub fn stag(&self, b: &Ref<Actor>, h: &Ref<Actor>, fight: bool, dt: f64) {
        if self.act.get() < 0. {
            if self.wait.get() <= 0. && fight && !self.foe.put(self.enemy(14.)).is_null() {
                self.act.set(0.);
                let dx: f64 = self.foe.peek().m.x() - b.m.x();
                let dz: f64 = self.foe.peek().m.z() - b.m.z();
                let l: f64 = hypot(dx, dz) + 1e-6;
                self.run.set(0, dx / l);
                self.run.set(1, dz / l);
                self.run.set(2, l + 6.);
                b.set_yaw(dx.atan2(dz));
                self.passed.clear();
                self.g.sound.at(&s!("deer"), b.m.x(), b.m.y() + 1.4, b.m.z(), 1., 0.6);
                self.g.sound.at(&s!("bigswing"), b.m.x(), b.m.y() + 1., b.m.z(), 0.8, 0.7);
            }
            return;
        }
        self.act.add(dt);
        let v: f64 = 17.;
        b.m.set_vx(self.run[0] * v);
        b.m.set_vz(self.run[1] * v);
        b.m.set_x(b.m.x() + b.m.vx() * dt);
        b.m.set_z(b.m.z() + b.m.vz() * dt);
        let y: f64 = self.g.world.peek().floor(b.m.x(), b.m.y() + 2.2, b.m.z());
        if y > 0. && (y - b.m.y()).abs() < 3. { b.m.set_y(b.m.y() + (y - b.m.y()) * min(1., dt * 14.)); }
        self.run.sub(2, v * dt);
        for i in 0..3 {
            self.g.fx.add(Fx::SPARK, b.m.x() + self.rnd.next_gaussian() * 0.3, b.m.y() + self.rnd.next_double() * 1.3, b.m.z()
                + self.rnd.next_gaussian() * 0.3, -self.run[0] * 2., 1., -self.run[1] * 2., 0.11, 0.7, 0xffff9a50_u32 as i32, 5., -1., 1.);
        }
        for o in List::copy_all(&self.g.mobs).iter() {
            if o.fair() && self.g.hostile(h, o.up_to::<Actor>()) && hypot(o.m.x() - b.m.x(), o.m.z() - b.m.z()) < 1.3 + o.m.w()
                && (o.m.y() - b.m.y()).abs() < 2.4 && self.passed.add(o.clone()) {
                self.p.hurt(&o, (8 * self.p.n(Perk::STAG)) as f64, self.run[0], self.run[1], 7., 3.5, 0);
                self.g.sound.at(&s!("thud"), o.m.x(), o.m.y(), o.m.z(), 0.9, 0.8);
            }
        }
        if self.run[2] <= 0. {
            self.act.set(-1.);
            self.wait.set(6.);
            self.g.fx.burst(Fx::PUFF, 14, b.m.x(), b.m.y() + 0.9, b.m.z(), 0.5, 1.6, 0.5, 0.9, 0x80ffb080_u32 as i32, 3., -0.4);
            self.show.set(0.);
            let q: Ref<Actor> = self.g.player.peek().a.clone();
            b.m.set_x(q.m.x());
            b.m.set_z(q.m.z());
        }
    }
    /// The Hundred Hands: a hail of fists that follows the hero's own blow.
    pub fn follow(&self, o: &Ref<Mob>) {
        if self.kind.get() != Perk::HANDS || self.p.guardian.get() != self.kind.get() || o.dead() { return; }
        self.foe.set(o.clone());
        if self.hits.get() <= 0 { self.hit_t.set(0.12); }
        self.hits.set(6);
        self.stay.set(max(self.stay.get(), 1.5));
    }
    pub fn hands(&self, b: &Ref<Actor>, h: &Ref<Actor>) {
        if self.hits.get() <= 0 || self.foe.peek().is_null() {
            self.hits.set(0);
            return;
        }
        let dx: f64 = self.foe.peek().m.x() - h.m.x();
        let dz: f64 = self.foe.peek().m.z() - h.m.z();
        let l: f64 = hypot(dx, dz) + 1e-6;
        self.face.set(dx.atan2(dz));
        self.gx.set(h.m.x() + dx / l * 0.3 - dz / l * 0.8);
        self.gz.set(h.m.z() + dz / l * 0.3 + dx / l * 0.8);
        self.gy.set(h.m.y() + 0.35);
        if b.f.peek().attack.peek().is_null() { b.f.peek().press(1); }
        if self.hit_t.get() > 0. { return; }
        self.hit_t.set(0.07);
        self.hits.sub(1);
        let x: f64 = self.foe.peek().m.x() + self.rnd.next_gaussian() * self.foe.peek().m.w() * 0.6;
        let y: f64 = self.foe.peek().m.y() + self.foe.peek().m.h() * (0.3 + self.rnd.next_double() * 0.6);
        let z: f64 = self.foe.peek().m.z() + self.rnd.next_gaussian() * self.foe.peek().m.w() * 0.6;
        self.arms.add(arr![x, y, z, 0., dx / l, dz / l]);
        self.p.hurt(&self.foe.get(), self.p.n(Perk::HANDS) as f64, dx, dz, 0.5, 0., 0);
        self.g.fx.burst(Fx::STAR, 5, x, y, z, 0.05, 2.5, 0.13, 0.25, Spirit::color(self.kind.get()), 6., 0.);
        self.g.sound.at(&s!("punch"), x, y, z, 0.55, 1.2 + self.rnd.next_double() * 0.5);
    }
    /// Sister Veil: steps in front of a blow.
    pub fn shield(&self, b: &Ref<actor::Blow>) -> bool {
        if self.kind.get() != Perk::VEILED || self.p.guardian.get() != self.kind.get() || self.wait.get() > 0. || self.body.peek().is_null()
            || b.damage.get() <= 0. { return false; }
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        self.wait.set((15 - 3 * self.p.n(Perk::VEILED)) as f64);
        self.act.set(0.);
        self.run.set(0, -b.dx.get());
        self.run.set(1, -b.dz.get());
        self.show.set(0.9);
        self.body.peek().m.set_x(h.m.x() - b.dx.get() * 0.8);
        self.body.peek().m.set_y(h.m.y() + 0.2);
        self.body.peek().m.set_z(h.m.z() - b.dz.get() * 0.8);
        self.body.peek().set_yaw((-b.dx.get()).atan2(-b.dz.get()));
        if !self.body.peek().f.peek().is_null() { self.body.peek().f.peek().play(&s!("cast"), &Style::st().CASTUP, &Motion::st().UPPER, 0.8); }
        let x: f64 = self.body.peek().m.x() - b.dx.get() * 0.5;
        let y: f64 = h.m.y() + 1.2;
        let z: f64 = self.body.peek().m.z() - b.dz.get() * 0.5;
        self.g.fx.burst(Fx::STAR, 30, x, y, z, 0.3, 3., 0.17, 0.6, Spirit::color(self.kind.get()), 6., 0.);
        self.g.sound.at(&s!("parry"), x, y, z, 0.9, 0.7);
        self.g.sound.at(&s!("spell_soft"), x, y, z, 0.7, 1.4);
        self.g.hud.word(&s!("Sister Veil catches the blow"));
        let mut o: Ref<Mob> = Default::default();
        if b.by.peek().bind_to(&mut o) && !b.bullet.get() { o.stagger(0.8); }
        true
    }
    pub fn veil(&self, b: &Ref<Actor>, dt: f64) {
        if self.act.get() < 0. { return; }
        self.act.add(dt);
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        self.gx.set(h.m.x() + self.run[0] * 0.9);
        self.gz.set(h.m.z() + self.run[1] * 0.9);
        self.gy.set(h.m.y() + 0.2);
        self.face.set(self.run[0].atan2(self.run[1]));
        if self.act.get() > 1.3 { self.act.set(-1.); }
    }
    /// The Quiet Hour: after a perfect dodge everything but the hero stands still.
    pub fn hush(&self) {
        if self.kind.get() != Perk::QUIET_HOUR || self.p.guardian.get() != self.kind.get() || self.body.peek().is_null() { return; }
        self.g.magic.still.set(max(self.g.magic.still.get(), 3.));
        self.act.set(0.);
        let h: Ref<Actor> = self.g.player.peek().a.clone();
        self.body.peek().f.peek().play(&s!("cast"), &Style::st().CASTUP, &Motion::st().UPPER, 0.5);
        self.g.fx.add(Fx::RING, h.m.x(), h.m.y() + 0.2, h.m.z(), 0., 0., 0., 11., 0.8, Spirit::color(self.kind.get()), 3., 0., 0.);
        self.g.fx.add(Fx::RING, h.m.x(), h.m.y() + 1.2, h.m.z(), 0., 0., 0., 7., 1.1, Spirit::color(self.kind.get()), 3., 0., 0.);
        self.g.sound.ui(&s!("slowtime"), 0.8, 0.7);
    }
    pub fn draw(&self) {
        if self.body.peek().is_null() || self.p.guardian.get() != self.kind.get() || self.show.get() < 0.015 { return; }
        let b = self.body.get();
        if b.ghost.get() >= 8. {
            let i = b.ghost.get() as i32 - 8;
            let cam = &self.g.cam;
            if let Some(w) = &*self.wraith.borrow() {
                #[cfg(feature = "tests")]
                let yaw = b.yaw() + self.shown_from.get();
                #[cfg(not(feature = "tests"))]
                let yaw = b.yaw();
                let bones = w.bones([b.m.x()-cam.x.get(), b.m.y()-cam.y.get(), b.m.z()-cam.z.get()], yaw);
                self.g.R.bodies.draw_15(&self.apparitions[i], bones, -1, 0, 0, &Arr::NULL, 0xffffff, 0xffffff, 0, 0., (1.-self.show.get()) as f32, b.ghost.get(), -1., 0, 0);
            }
            return;
        }
        self.body.get().draw(false);
        for a in self.arms.iter() {
            let k: f64 = 1. - (1. - min(1., a[3] * 1.6)).powf(3.);
            let back: f64 = (1. - k) * 1.3;
            let q: Arr<f64> = self.body.peek().hand(0, self.body.peek().model.peek().scale.get() * self.body.peek().scale());
            self.body.get().arm(a[0] - a[4] * back - q[0], a[1] - q[1], a[2] - a[5] * back - q[2], max(0.2,
                1. - (if a[3] > 0.6 { (1. - a[3]) * 2.2 } else { 0.85 })) as f32);
        }
    }
}

