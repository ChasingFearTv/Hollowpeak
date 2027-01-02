#[allow(unused_imports)]
use crate::prelude::*;

/// Tap to cycle, hold and point to pick. The centre cancels a hold.
#[derive(Default)]
#[repr(C)]
pub struct Radial {
    pub p: Fin<Ref<Player>>,
    pub options: Fin<List<Any>>,
    pub key: Var<Key>,
    pub elapsed: Var<f64>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub preview: Var<f64>,
    pub selected: Var<i32>,
    pub step: Var<i32>,
    pub spirits: Var<bool>,
}
impl rt::Obj for Radial {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 356, name: "hp.Radial", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.options, to);
        rt::cycles::see(&self.key, to);
    }
}
#[allow(dead_code)]
impl Radial {
    pub fn new(p: &Ref<Player>) -> Ref<Radial> {
        let it = Ref::<Radial>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Ref<Player>) {
        Fin::init(&self.options, List::new());
        self.selected.set(-1);
        Fin::init(&self.p, p.clone());
    }
    /// How many go on the outer ring. A full grimoire does not fit on one, so the rest make a second ring inside.
    pub fn outer(&self) -> i32 {
        let n: i32 = self.options.size();
        if n <= 18 { n } else { (n * 3 + 4) / 5 }
    }
    pub fn open(&self) -> bool { !self.key.get().is_null() && self.elapsed.get() >= 0.22 }
    pub fn index(&self) -> i32 {
        self.options.index_of(&(if self.spirits.get() { Any::of(self.p.perks.guardian.get()) } else { Any::of(self.p.spell.get()) }))
    }
    pub fn next(&self) -> i32 { floor_mod(self.index() + self.step.get(), self.options.size()) }
    pub fn gather(&self, ghosts: bool) {
        self.spirits.set(ghosts);
        self.options.clear();
        if self.spirits.get() {
            for v in self.p.perks.slots.iter() {
                if v.way.get() == perk::Way::SPIRIT && !self.options.contains(&Any::of(v)) { self.options.add(Any::of(v)); }
            }
        } else {
            for s in Spell::values().iter() {
                if self.p.g.creative.get() || self.p.knows[s.ordinal()] > 0 { self.options.add(Any::of(s)); }
            }
        }
    }
    pub fn choose(&self, i: i32) {
        let o: Any = self.options.get(i);
        let mut s: Spell = Default::default();
        if o.bind_to(&mut s) {
            self.p.spell.set(s);
            self.p.g.hud.spell_t.set(2.);
        } else { self.p.perks.pick(o.take::<Perk>()); }
        self.p.g.sound.ui(&s!("click"), 0.4, 1.25);
        self.preview.set(3.);
    }
    pub fn update(&self, dt: f64, active: bool) -> bool {
        let w: Ref<Window> = self.p.g.win.clone();
        self.preview.set(max(0., self.preview.get() - dt));
        if !active {
            self.key.set(Key::NULL);
            return false;
        }
        if self.key.get().is_null() && (Key::SPELL.hit(&w) || Key::SPIRIT.hit(&w)) {
            self.key.set(if Key::SPELL.hit(&w) { Key::SPELL } else { Key::SPIRIT });
            self.gather(self.key.get() == Key::SPIRIT);
            if self.options.is_empty() {
                self.p.g.toast(&(if self.spirits.get() { s!("Equip a guardian spirit card first") } else { s!("Read a spell book to learn a spell") }));
                self.key.set(Key::NULL);
                return false;
            }
            self.step.set(if Key::EXTRA.held(&w) { -1 } else { 1 });
            self.elapsed.set(self.x.put(self.y.put(0.)));
            self.selected.set(-1);
        }
        if self.key.get().is_null() { return false; }
        self.elapsed.add(dt);
        let wheel: bool = self.open();
        if wheel {
            self.x.add(w.dx.get());
            self.y.add(w.dy.get());
            let r: f64 = hypot(self.x.get(), self.y.get());
            if r > 115. {
                self.x.mul(115. / r);
                self.y.mul(115. / r);
            }
            let n: i32 = self.options.size();
            let out: i32 = self.outer();
            // pushed far the pointer picks from the outer ring, held near the middle from the inner
            let (first, count) = if out == n || r > 55. { (0, out) } else { (out, n - out) };
            self.selected.set(if r < 12. { -1 } else {
                first + floor_mod(round(self.x.get().atan2(-self.y.get()) * count as f64 / (2. * PI)) as i32, count)
            });
        }
        if !self.key.get().held(&w) {
            if !wheel { self.choose(self.next()); } else if self.selected.get() >= 0 { self.choose(self.selected.get()); }
            self.key.set(Key::NULL);
        }
        wheel
    }
    pub fn name(&self, i: i32) -> Str {
        let mut s: Spell = Default::default();
        if self.options.get(i).bind_to(&mut s) { s.title.clone() } else { self.options.get(i).take::<Perk>().title.clone() }
    }
    pub fn icon(&self, i: i32) -> i32 {
        let mut s: Spell = Default::default();
        if self.options.get(i).bind_to(&mut s) { s.book() } else { self.options.get(i).take::<Perk>().icon.get() }
    }
    pub fn draw(&self, u: &Ref<Ui>, cx: f32, cy: f32) {
        if self.options.is_empty() { return; }
        if !self.open() {
            if self.preview.get() <= 0. { return; }
            let i: i32 = self.next();
            let py: f32 = u.h.get() - 180.;
            let label: Str = cat!("Next   ", self.name(i));
            u.panel(22., py, max(192., u.width(&label, 17., 0) + 80.), 58., 18., Hud::INK, Hud::TEAL, 1.5);
            u.icon(self.p.g.gear.icon_1(self.icon(i)), 31., py + 8., 42., 0xffffffff_u32 as i32);
            u.text(&label, 82., py + 36., 17., Hud::CREAM, 0., 0);
            return;
        }
        let r: f32 = min(204., cy * 0.53);
        u.panel(cx - r - 54., cy - r - 54., r * 2. + 108., r * 2. + 108., r + 54., 0xd0101c25_u32 as i32, Hud::GOLD, 2.);
        u.ring(cx, cy, r, 2., 1., 0x9075b4aa_u32 as i32, 0);
        {
            let mut i: i32 = 0;
            while i < self.options.size() {
                let out: i32 = self.outer();
                let (k, count, ring) = if i < out { (i, out, r) } else { (i - out, self.options.size() - out, r - 62.) };
                let a: f64 = (k * 2) as f64 * PI / count as f64;
                let sx: f32 = cx + ring * a.sin() as f32;
                let sy: f32 = cy - ring * a.cos() as f32;
                let on: bool = i == self.selected.get();
                let d: f32 = min(70., ring * 6.2832 / count as f32 - 3.);
                u.panel(sx - d / 2., sy - d / 2., d, d, d / 2., if on { 0xff29615e_u32 as i32 } else { Hud::INK },
                    if on { Hud::TEAL } else if i == self.index() { Hud::GOLD } else { Hud::DIM }, (if on { 4 } else { 2 }) as f32);
                u.icon(self.p.g.gear.icon_1(self.icon(i)), sx - d * 0.36, sy - d * 0.36, d * 0.72, 0xffffffff_u32 as i32);
                i += 1;
            }
        }
        u.text(&(if self.spirits.get() { s!("Guardian spirits") } else { s!("Spells") }), cx, cy - 36., 18., Hud::GOLD, 0.5, 0);
        u.text(&(if self.selected.get() < 0 { s!("Point to choose") } else { self.name(self.selected.get()) }), cx, cy + 5., 23., Hud::CREAM, 0.5, 1);
        u.text(&(if self.selected.get() < 0 { s!("Release to cancel") } else { s!("Release to select") }), cx, cy + 39., 16., Hud::TEAL, 0.5, 0);
        u.rect(cx + self.x.get() as f32 - 4., cy + self.y.get() as f32 - 4., 8., 8., 4., Hud::TEAL);
    }
}

