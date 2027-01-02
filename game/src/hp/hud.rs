#[allow(unused_imports)]
use crate::prelude::*;

/// Everything drawn over the world while playing: hearts, stamina, hotbar, map, messages, target bars and damage numbers.
#[derive(Default)]
#[repr(C)]
pub struct Hud {
    pub g: Fin<Ref<Game>>,
    pub u: Fin<Ref<Ui>>,
    pub target: Var<Ref<Actor>>,
    pub target_t: Var<f64>,
    pub toast: Var<Str>,
    pub title: Var<Str>,
    pub sub: Var<Str>,
    pub word: Var<Str>,
    pub goal_text: Var<Str>,
    pub toast_t: Var<f64>,
    pub banner_t: Var<f64>,
    pub word_t: Var<f64>,
    pub goal_t: Var<f64>,
    pub style_t: Var<f64>,
    pub hit_t: Var<f64>,
    pub fps: Var<f64>,
    pub frames: Var<f64>,
    pub fps_show: Var<f64>,
    pub crit: Var<bool>,
    pub style: Var<Ref<Style>>,
    pub lag: Var<f64>,
    pub attacker: Var<Ref<Mob>>,
    pub incoming: Var<f64>,
    pub hp_shown: Var<f64>,
    pub got: Fin<List<Ref<Got>>>,
    pub alerts: Fin<List<Arr<Any>>>,
    pub map: Fin<i32>,
    pub mapped: Fin<Map<i64, Ref<Chunk>>>,
    pub map_t: Var<f64>,
    pub paintings: Fin<Ref<CardArt>>,
    pub awards: Fin<Deque<Ref<Award>>>,
    pub award_t: Var<f64>,
    pub near: Fin<List<Ref<Mob>>>,
    pub tags: Fin<List<Arr<f32>>>,
    pub stam_shown: Var<f64>,
    pub mana_shown: Var<f64>,
    pub heart_pop: Var<f64>,
    pub had: Var<i32>,
    pub grew: Var<i32>,
    /// Shows the name of the chosen spell for a moment.
    pub spell_t: Var<f64>,
    pub last_held: Var<Ref<items::Stack>>,
    pub held_t: Var<f64>,
    pub shown_for: Var<Ref<Actor>>,
    pub learned_shown: Var<f64>,
    // ------------------------------------------------------------ the name of whatever is in sight
    pub seen_name: Var<Str>,
    pub seen_note: Var<Str>,
    pub seen_icon: Var<i32>,
    pub seen_mark: Var<i32>,
    pub seen_t: Var<f64>,
    pub seen_before: Var<Any>,
}
impl rt::Obj for Hud {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 268, name: "hp.Hud", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.u, to);
        rt::cycles::see(&self.target, to);
        rt::cycles::see(&self.style, to);
        rt::cycles::see(&self.attacker, to);
        rt::cycles::see(&self.got, to);
        rt::cycles::see(&self.alerts, to);
        rt::cycles::see(&self.mapped, to);
        rt::cycles::see(&self.paintings, to);
        rt::cycles::see(&self.awards, to);
        rt::cycles::see(&self.near, to);
        rt::cycles::see(&self.tags, to);
        rt::cycles::see(&self.last_held, to);
        rt::cycles::see(&self.shown_for, to);
        rt::cycles::see(&self.seen_before, to);
    }
}
#[allow(dead_code)]
impl Hud {
    pub const INK: i32 = 0xd8121920_u32 as i32;
    pub const INK2: i32 = 0xb0121920_u32 as i32;
    pub const GOLD: i32 = 0xffd9b468_u32 as i32;
    pub const CREAM: i32 = 0xfff4ead2_u32 as i32;
    pub const DIM: i32 = 0xffa9a492_u32 as i32;
    pub const TEAL: i32 = 0xff5fdccb_u32 as i32;
    pub const RED: i32 = 0xffe8574a_u32 as i32;
    pub const GREEN: i32 = 0xff8fd05a_u32 as i32;
    pub const MAP: i32 = 1024;
    // ------------------------------------------------------------ health, stamina and magic power
    /// Ten hearts to a line and two lines. When they are full each further heart gained improves one of them instead: larger, a bolder outline, metal, gold.
    pub const LINE: i32 = 10;
    pub const HEARTS: i32 = 20;
    pub const EP: i32 = 0xffc8a0ff_u32 as i32;
    pub fn new(g: &Ref<Game>) -> Ref<Hud> {
        let it = Ref::<Hud>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.toast.set(s!(""));
        self.title.set(s!(""));
        self.sub.set(s!(""));
        self.word.set(s!(""));
        self.goal_text.set(s!(""));
        self.banner_t.set(-1.);
        self.hp_shown.set(20.);
        Fin::init(&self.got, List::new());
        Fin::init(&self.alerts, List::new());
        Fin::init(&self.mapped, Map::new());
        Fin::init(&self.awards, Deque::new());
        Fin::init(&self.near, List::new());
        Fin::init(&self.tags, List::new());
        self.had.set(-1);
        Fin::init(&self.g, g.clone());
        Fin::init(&self.u, g.R.ui.clone());
        Fin::init(&self.map, Gpu::tex(glc::GL_RGBA8, Hud::MAP, Hud::MAP, 1, glc::GL_LINEAR, glc::GL_REPEAT));
        self.u.picture.set(self.map.get());
        Fin::init(&self.paintings, CardArt::new(&self.u));
        self.clear();
    }
    pub fn clear(&self) {
        Gl::gl_clear_tex_image(self.map.get(), 0, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE,
            &(if Arr::<i8>::new(0).len() == 0 { Default::default() } else { Default::default() }));
        self.mapped.clear();
        self.got.clear();
        self.alerts.clear();
        self.target.set(Ref::NULL);
        self.banner_t.set(-1.);
        self.toast_t.set(0.);
        self.word_t.set(0.);
        self.goal_t.set(0.);
        self.awards.clear();
        self.award_t.set(0.);
    }
    pub fn toast(&self, s: &Str) {
        self.toast.set(s.clone());
        self.toast_t.set(2.6);
    }
    pub fn banner(&self, t: &Str, s: &Str) {
        self.title.set(t.clone());
        self.sub.set(s.clone());
        self.banner_t.set(0.);
    }
    pub fn word(&self, s: &Str) {
        self.word.set(s.clone());
        self.word_t.set(1.3);
    }
    pub fn earned(&self, a: &Ref<Achievement>, pays: bool) { self.awards.add(Award::new(a, pays)); }
    pub fn award(&self, y: f32, dt: f64) {
        let won: Ref<Award> = self.awards.peek();
        if self.award_t.get() <= 0. {
            self.award_t.set(4.);
            self.g.sound.ui(&s!("goal"), 0.55, 1.14);
        }
        let a: Ref<Achievement> = won.badge.clone();
        self.u.alpha.set(min(1., self.award_t.get() * 3.) as f32);
        let w: f32 = 374.;
        self.u.panel(26., y, w, 76., 12., 0xf0162936_u32 as i32, Hud::GOLD, 1.6);
        self.u.ring(67., y + 38., 27., 2., 1., Hud::GOLD, Hud::INK);
        self.u.icon(self.g.gear.icon_1(a.icon), 47., y + 18., 40., -1);
        self.u.text(&s!("Achievement unlocked"), 109., y + 28., 17., Hud::GOLD, 0., 0);
        if won.pays { self.u.text(&cat!("+", a.xp, " XP"), 26. + w - 15., y + 28., 17., Hud::TEAL, 1., 0); }
        self.u.text(&a.title, 109., y + 57., 22., Hud::CREAM, 0., 1);
        self.u.alpha.set(1.);
        self.award_t.sub(dt);
        if self.award_t.get() <= 0. { self.awards.pop(); }
    }
    pub fn goal(&self, s: &Str) {
        self.goal_text.set(s.clone());
        self.goal_t.set(4.);
    }
    pub fn style(&self, s: &Ref<Style>) {
        self.style.set(s.clone());
        self.style_t.set(3.2);
    }
    pub fn hit(&self, head: bool) {
        self.hit_t.set(0.22);
        self.crit.set(head);
    }
    pub fn alert(&self, m: &Ref<Mob>) { self.alerts.add(arr![Any::of(m.clone()), Any::of(1.1)]); }
    pub fn got(&self, s: &Ref<items::Stack>) {
        for q in self.got.look() {
            if s.tool.peek().is_null() && q.s.peek().same(s) {
                q.s.peek().n.add(s.n.get());
                q.t.set(rt::names::max(q.t.get(), 2.4));
                return;
            }
        }
        let q: Ref<Got> = Got::new();
        q.s.set(s.clone());
        q.t.set(3.);
        self.got.add(q.clone());
        if self.got.size() > 7 { self.got.remove_at(0); }
    }
    /// World position to interface coordinates; z is the distance ahead (negative behind the camera).
    pub fn project(&self, x: f64, y: f64, z: f64) -> Arr<f32> {
        let c: Ref<Camera> = self.g.cam.clone();
        let dx: f64 = x - c.x.get();
        let dy: f64 = y - c.y.get();
        let dz: f64 = z - c.z.get();
        let cy: f64 = c.yaw.get().cos();
        let sy: f64 = c.yaw.get().sin();
        let cp: f64 = c.pitch.get().cos();
        let sp: f64 = c.pitch.get().sin();
        let r: f64 = dx * cy + dz * sy;
        let f: f64 = dx * sy * cp + dy * sp - dz * cy * cp;
        let up: f64 = -dx * sy * sp + dy * cp + dz * cy * sp;
        let t: f64 = (c.fov.get() / 2.).tan();
        let a: f64 = self.u.w.get() as f64 / self.u.h.get() as f64;
        arr![((self.u.w.get() / 2.) as f64 * (1. + r / rt::names::max(0.01, f) / t / a)) as f32,
            ((self.u.h.get() / 2.) as f64 * (1. - up / rt::names::max(0.01, f) / t)) as f32, f as f32]
    }
    pub fn slot(&self, x: f32, y: f32, s: f32, q: &Ref<items::Stack>, on: bool) {
        if !(on && self.u.part(&s!("slot on"), x, y, s, s, -1)) && !self.u.part(&s!("slot"), x, y, s, s, -1) {
            self.u.panel(x, y, s, s, 10., if on { 0xe02c3a42_u32 as i32 } else { Hud::INK2 }, if on { Hud::GOLD } else { 0x50d9b468 },
                if on { 2.5 } else { 1.2 });
        }
        if !q.is_null() {
            let r: i32 = Rarity::of_stack(q).ordinal();
            if r > 0 {
                let c: i32 = Rarity::at(r).color.get();
                self.u.panel(x + 3., y + 3., s - 6., s - 6., 8., (if r > 2 { 0x38 } else { 0x20 }) << 24 | c, (if r > 2 { 0xf0 } else { 0x90 }) << 24 | c,
                    if r > 2 { 2. } else { 1.2 });
            }
            self.stack(x, y, s, q);
        }
    }
    /// The picture of an item with the light of its rarity around it.
    pub fn item(&self, q: &Ref<items::Stack>, x: f32, y: f32, s: f32, tint: i32) {
        let r: Rarity = Rarity::of_stack(q);
        let cell: i32 = self.g.gear.icon(q);
        if r != Rarity::COMMON {
            self.u.glow(x - s * 0.06, y - s * 0.06, s * 1.12, r.color.get(), r.glow() * (tint as u32 >> 24) as i32 as f32 / 255., self.g.clock.get()
                + x as f64 * 0.013);
        }
        self.u.icon(cell, x, y, s, tint);
        if r.ordinal() > 2 && (tint as u32 >> 24) as i32 > 200 {
            self.u.shine(cell, x, y, s, r.color.get(), if r == Rarity::LEGENDARY { 1. } else { 0.55 }, self.g.clock.get() + (x + y) as f64 * 0.004);
        }
    }
    /// How often the heart in a slot has been improved when the hero has earned so many; -1 for no heart.
    pub fn stage(units: i32, i: i32) -> i32 {
        let over: i32 = rt::names::max(0, units - Hud::HEARTS);
        if i >= min(units, Hud::HEARTS) { -1 } else { over / Hud::HEARTS + (if i < over % Hud::HEARTS { 1 } else { 0 }) }
    }
    /// Draws hearts from a corner; returns the height below them.
    pub fn gauges(&self, x: f32, mut y: f32, k: f32, dt: f64) -> f32 {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let units: i32 = (a.max() / 2. - 1e-6).ceil() as i32;
        let n: i32 = min(units, Hud::HEARTS);
        let s: f32 = 33. * k;
        let step: f32 = 38. * k;
        let shine: f32 = (self.g.clock.get() * 0.45 % 3.) as f32 * 2.4 - 2.;
        if self.had.get() >= 0 && units > self.had.get() {
            self.heart_pop.set(1.);
            self.grew.set(self.had.get());
        }
        self.had.set(units);
        self.heart_pop.set(rt::names::max(0., self.heart_pop.get() - dt * 0.9));
        let mut all: f64 = 0.;
        let mut left: f64 = self.hp_shown.get() / (2. * units as f64);
        for i in 0..n { all += (1 + Hud::stage(units, i)) as f64; }
        let low: bool = a.hp() <= rt::names::max(4., a.max() * 0.15);
        for i in 0..n {
            let q: i32 = Hud::stage(units, i);
            let v: i32 = min(q, 4);
            let share: f64 = (1 + q) as f64 / all;
            let mut fill: f64 = rt::names::max(0., min(1., left / share));
            let last: bool = left > 0. && left <= share + 1e-9;
            left -= share;
            if fill > 0.995 { fill = 1.; }
            let mut z: f32 = s * (if v > 0 { 1.13 } else { 1. });
            if low && last { z *= (1. + 0.11 * (self.g.clock.get() * 9.).sin()) as f32; }
            if self.heart_pop.get() > 0. && Hud::stage(self.grew.get(), i) != q { z *= (1. + 0.55 * (min(1., self.heart_pop.get() * 1.6) * PI).sin()) as f32; }
            let cx: f32 = x + ((i % Hud::LINE) as f32 + 0.5) * step;
            let cy: f32 = y + (i / Hud::LINE) as f32 * step + step / 2.;
            let hv: Str = if v == 4 && self.u.has(&s!("heart gold")) { s!("heart gold") } else if v == 3
                && self.u.has(&s!("heart metal")) { s!("heart metal") } else if v < 3 { s!("heart") } else { s!("") };
            if self.u.has(&hv) {
                if !self.u.image(&s!("heart empty"), cx - z / 2., cy - z / 2., z, z, 1., -1) { self.u.image(&hv, cx - z / 2., cy - z / 2., z, z, 1.,
                    0x70202028); }
                self.u.image(&hv, cx - z / 2., cy - z / 2., z, z, fill as f32, -1);
            } else {
                self.u.heart(cx - z / 2., cy - z / 2., z, fill as f32, if v == 4 { 0xffffc845_u32 as i32 } else if v == 3 { 0xffe0c8d0_u32 as i32 } else { 0xfff4606e_u32 as i32 }, if v == 4 { 0xff8f5a12_u32 as i32 } else if v == 3 { 0xff5d687c_u32 as i32 } else { 0xff86203a_u32 as i32 }, if v >= 2 { 0.23 } else { 0.12 }, v >= 3, shine - i as f32 * 0.10);
            }
        }
        y += ((n + Hud::LINE - 1) / Hud::LINE) as f32 * step + 7. * k;
        y + 6. * k
    }
    // A plain bar; it grows longer with its owner until it is as wide as a line of hearts.
    /// Stamina and magic power, bold, side by side on top of the experience.
    pub fn bars(&self, x: f32, y: f32, w: f32) {
        let p: Ref<Player> = self.g.player.get();
        let f: Ref<Fighter> = p.a.f.get();
        let worn: bool = f.tired.get() > 0. || p.sprinting.get() && f.stamina.get() < 20.;
        let gap: f32 = 12.;
        let half: f32 = (w - gap) / 2.;
        let old: f32 = self.u.alpha.get();
        self.bar(&s!("stamina bar"), x, y, half, self.stam_shown.get() / rt::names::max(1., f.max_stamina.get()), if worn { 0.7
            + 0.3 * (p.a.age() * 11.).sin() as f32 } else { 1. }, if worn { Hud::RED } else { 0xff8ee04e_u32 as i32 }, worn);
        self.bar(&s!("mana bar"), x + half + gap, y, half, self.mana_shown.get() / rt::names::max(1., p.max_mana()), 1., 0xff5aa8ff_u32 as i32, false);
        self.u.alpha.set(old);
    }
    pub fn bar(&self, name: &Str, x: f32, y: f32, w: f32, now: f64, light: f32, c: i32, worn: bool) {
        let h: f32 = 15.;
        let old: f32 = self.u.alpha.get();
        let f: f32 = rt::names::max(0., min(1., now)) as f32 * w;
        if !self.u.part(&s!("bar"), x - 4., y - 4., w + 8., h + 8., -1) {
            self.u.panel(x - 3., y - 3., w + 6., h + 6., h / 2. + 3., 0xd00c1016_u32 as i32, 0xa0d9b468_u32 as i32, 1.6);
        }
        self.u.alpha.set(old * light);
        if f > 1. && !self.u.image(name, x, y, w, h, f / w, if worn { 0xffff8070_u32 as i32 } else { -1 }) { self.u.rect(x, y, rt::names::max(f, h), h, h / 2.,
            c); }
        self.u.alpha.set(old);
    }
    pub fn stack(&self, x: f32, y: f32, s: f32, q: &Ref<items::Stack>) {
        let p: f32 = s * 0.07;
        self.item(q, x + p, y + p, s - p * 2., 0xffffffff_u32 as i32);
        if q.n.get() > 1 { self.u.label(&cat!(q.n.get()), x + s - 6., y + s - 7., s * 0.27, Hud::CREAM, 1., 0); }
        if !q.tool.peek().is_null() && q.tool.peek().used.get() > 0 {
            let k: f32 = 1. - q.tool.peek().used.get() as f32 / q.tool.peek().uses() as f32;
            self.u.rect(x + 8., y + s - 9., s - 16., 4., 2., 0xa0000000_u32 as i32);
            self.u.rect(x + 8., y + s - 9., (s - 16.) * k, 4., 2., if k > 0.5 { Hud::GREEN } else if k > 0.2 { Hud::GOLD } else { Hud::RED });
        }
        if !q.wear.peek().is_null() && q.wear.peek().used.get() > 0 {
            let k: f32 = 1. - q.wear.peek().used.get() as f32 / q.wear.peek().uses() as f32;
            self.u.rect(x + 8., y + s - 9., s - 16., 4., 2., 0xa0000000_u32 as i32);
            self.u.rect(x + 8., y + s - 9., (s - 16.) * k, 4., 2., if k > 0.5 { Hud::GREEN } else if k > 0.2 { Hud::GOLD } else { Hud::RED });
        }
    }
    pub fn name_color(q: &Ref<items::Stack>) -> i32 {
        let r: Rarity = Rarity::of_stack(q);
        if r == Rarity::COMMON { Hud::CREAM } else { r.argb() }
    }
    /// What people say, above their heads; the hero's own words stand at the bottom while looking through their eyes.
    pub fn speed_lines(&self, cx: f32, cy: f32, strength: f64) {
        for i in 0_i32..36 {
            let phase: f64 = (self.g.clock.get() * (1.55 + 0.19 * (i % 5) as f64) + i as f64 * 0.618034) % 1.;
            let angle: f64 = i as f64 * 2.399963;
            let x: f64 = angle.cos();
            let y: f64 = angle.sin();
            let scale: f64 = 1. / rt::names::max(x.abs(), y.abs());
            let dx: f32 = (cx as f64 * x * scale) as f32;
            let dy: f32 = (cy as f64 * y * scale) as f32;
            let r: f32 = (0.54 + 0.46 * phase + 0.04 * (i % 3) as f64) as f32;
            let len: f32 = (0.12 + 0.19 * phase) as f32;
            let alpha: i32 = (strength * (116 + 15 * (i % 4)) as f64 * (PI * phase).sin()) as i32;
            self.u.streak(cx + r * dx, cy + r * dy, len * dx, len * dy, 1.32 + 0.36 * (i % 3) as f32, alpha << 24 | 0xe4f8ff);
        }
    }
    pub fn spoken(&self, open: bool) {
        if open || !self.g.opt.words.get() { return; }
        let full: List<Arr<f32>> = List::new();
        for s in self.g.voices.now.iter() {
            if !s.shown.get() || s.who.peek().dead() { continue; }
            let me: bool = s.who.get() == self.g.player.peek().a;
            let d: f64 = if me { 0. } else { s.who.peek().dist(&self.g.player.peek().a) };
            if d > 15. { continue; }
            let mut p: Arr<f32> = Default::default();
            if me && self.g.player.peek().first.get() { p = arr![self.u.w.get() / 2., self.u.h.get() - 190., 1.]; } else {
                p = self.project(s.who.peek().m.x(), s.who.peek().m.y() + s.who.peek().m.h() + (if me { 0.30 } else { 0.62 }), s.who.peek().m.z());
            }
            if (p[2] as f64) < 0.3 { continue; }
            let size: f32 = rt::names::max(17., 21. - d * 0.3) as f32;
            let max: f32 = 330.;
            let mut wide: f32 = 0.;
            let l: List<Str> = List::new();
            let b: Text = Text::new();
            for w in s.text.peek().split(&s!(" ")).iter() {
                if b.len() > 0 && self.u.width(&cat!(b, " ", w), size, 0) > max {
                    l.add(b.to_str());
                    b.set_len(0);
                }
                if b.len() > 0 { b.append(&(' ' as u16)); }
                b.append(&w);
            }
            l.add(b.to_str());
            for q in l.iter() { wide = rt::names::max(wide, self.u.width(&q, size, 0)); }
            let lh: f32 = size * 1.22;
            let h: f32 = l.size() as f32 * lh + 14.;
            let x: f32 = rt::names::max(10., min(self.u.w.get() - wide - 34., p[0] - wide / 2. - 12.));
            let mut y: f32 = p[1] - h - 24.;
            {
                let mut i: i32 = 0;
                while i < full.size() {
                    let q: Arr<f32> = full.get(i);
                    if x < q[0] + q[2] + 4. && q[0] < x + wide + 28. && y < q[1] + q[3] + 4. && q[1] < y + h + 4. {
                        y = q[1] - h - 5.;
                        i = -1;
                    }
                    i += 1;
                }
            }
            y = rt::names::max(8., y);
            full.add(arr![x, y, wide + 24., h]);
            self.u.alpha.set((min(1., min(s.left.get() * 3., (s.all.get() - s.left.get()) * 6.)) * min(1., (15. - d) / 3.)) as f32);
            self.u.panel(x, y, wide + 24., h, 12., 0xc8141a20_u32 as i32, if me { 0x9068c8c0_u32 as i32 } else { 0x70d9b468 }, 1.2);
            {
                let mut i: i32 = 0;
                while i < l.size() {
                    self.u.text(&l.get(i), x + 12. + wide / 2., y + 7. + lh * (i as f32 + 0.78), size, Hud::CREAM, 0.5, 0);
                    i += 1;
                }
            }
            self.u.alpha.set(1.);
        }
    }
    pub fn draw(&self, dt: f64) {
        self.frames.add(1.);
        self.fps.add(dt);
        if self.fps.get() > 0.5 {
            self.fps_show.set(self.frames.get() / self.fps.get());
            self.frames.set(self.fps.put(0.));
        }
        self.chart();
        if self.g.state.get() != Game::PLAY { return; }
        let p: Ref<Player> = self.g.player.get();
        let a: Ref<Actor> = p.a.clone();
        let f: Ref<Fighter> = a.f.get();
        let w: f32 = self.u.w.get();
        let h: f32 = self.u.h.get();
        let cx: f32 = w / 2.;
        let cy: f32 = h / 2.;
        let open: bool = self.g.menu.is_open();
        // the sky darkens while a storm is called
        let gloom: f64 = self.g.magic.vfx.gloom.get();
        if gloom > 0. {
            let a: i32 = (86. * min(1., gloom / 0.6) * min(1., (2.8 - gloom) / 0.3 + 0.2)) as i32;
            if a > 0 { self.u.rect(0., 0., w, h, 0., a << 24 | 0x0a0c24); }
        }
        // Detect Life shows the living even through walls
        for (at, col, a) in self.g.magic.marks() {
            let s: Arr<f32> = self.project(at[0], at[1], at[2]);
            if (s[2] as f64) < 0.3 || a <= 0. { continue; }
            let r: f32 = (140. / s[2]).clamp(5., 30.);
            self.u.ring(s[0], s[1], r, 2.5, 1., col & 0xffffff | ((230. * a) as i32) << 24, 0);
            self.u.rect(s[0] - 2.5, s[1] - 2.5, 5., 5., 2.5, col & 0xffffff | ((200. * a) as i32) << 24);
        }
        if !open && p.rush.get() > 0.02 { self.speed_lines(cx, cy, p.rush.get()); }
        // floating things in the world
        self.g.marks.signs(&me(self));
        for n in self.g.numbers.iter() {
            let s: Arr<f32> = self.project(n[0], n[1], n[2]);
            if (s[2] as f64) < 0.3 { continue; }
            let k: f32 = min(1., (0.9 - n[4]) * 4.) as f32;
            let z: f32 = ((if n[5] == 1. { 34 } else if n[5] == 2. { 31 } else if n[5] == 3. { 21 } else { 25 }) as f64 * (1. + rt::names::max(0.,
                0.15 - n[4]) * 3.)) as f32;
            self.u.alpha.set(k);
            let t: Str = if n[3] < 1. { say!(&s!("%.1f"), n[3]) } else { cat!(rt::names::round(n[3])) };
            self.u.label(&t, s[0], s[1], z, if n[5] == 1. { 0xffffd25a_u32 as i32 } else if n[5] == 2. { 0xffff9a48_u32 as i32 } else if n[5] == 3. { 0xff9aabb6_u32 as i32 } else { Hud::CREAM }, 0.5, 0);
        }
        self.u.alpha.set(1.);
        for i in (0..=self.alerts.size() - 1).rev() {
            let o: Arr<Any> = self.alerts.get(i);
            let m: Ref<Mob> = o[0].clone().take::<Ref<Mob>>();
            let t: f64 = o[1].clone().take::<f64>() - dt;
            o.set(1, Any::of(t));
            if t <= 0. || m.dead() {
                self.alerts.remove_at(i);
                continue;
            }
            let s: Arr<f32> = self.project(m.m.x(), m.m.y() + m.m.h() + 0.45, m.m.z());
            if s[2] as f64 > 0.3 {
                self.u.label(&s!("!"), s[0], s[1] - rt::names::max(0., t - 0.9) as f32 * 60., 46., 0xffffb03a_u32 as i32, 0.5, 1);
            }
        }
        // names of the people around, the nearest first; a name that would cover another one stays away
        self.near.clear();
        self.tags.clear();
        if !open {
            for m in self.g.mobs.iter() {
                if m.kind.get() == actor::Kind::FOLK && !m.dead() && m.dist(&a) < 9. { self.near.add(m.clone()); }
            }
        }
        self.near.sort(|m: &Ref<Mob>, o: &Ref<Mob>| compare(m.dist(&a), o.dist(&a)));
        for m in self.near.iter() {
            let s: Arr<f32> = self.project(m.m.x(), m.m.y() + m.m.h() + 0.42, m.m.z());
            if s[2] as f64 > 0.3 {
                let half: f32 = rt::names::max(self.u.width(&m.name.get(), 21., 0), self.u.width(&m.job().title, 15., 0)) / 2. + 6.;
                let mut hidden: bool = false;
                for q in self.tags.look() { hidden |= (q[0] - s[0]).abs() < q[2] + half && (q[1] - s[1]).abs() < 44.; }
                if hidden { continue; }
                self.tags.add(arr![s[0], s[1], half]);
                self.u.alpha.set(min(1., (9. - m.dist(&a)) / 2.) as f32);
                self.u.label(&m.name.get(), s[0], s[1], 21., Hud::CREAM, 0.5, 0);
                self.u.label(&m.job().title, s[0], s[1] + 19., 15., Hud::GOLD, 0.5, 0);
                self.u.alpha.set(1.);
            }
        }
        self.spoken(open);
        self.asks();
        if open && self.g.menu.screen.get() != Menu::TRADE { return; }
        // hearts and stamina
        self.hp_shown.set(self.hp_shown.get() + (a.hp() - self.hp_shown.get()) * min(1., dt * 8.));
        self.stam_shown.add((f.stamina.get() - self.stam_shown.get()) * min(1., dt * 14.));
        self.mana_shown.add((p.mana.get() - self.mana_shown.get()) * min(1., dt * 10.));
        let mut under: f32 = 30.;
        self.g.ease.quiet(dt);
        self.u.veil.set(self.g.ease.shown.get());
        if !self.g.creative.get() { under = self.gauges(28., 22., 1., dt); }
        self.u.veil.set(1.);
        if p.breath.get() < 19.5 {
            let mut s: Arr<f32> = self.project(a.m.x() + p.yaw.get().cos() * 0.55, a.m.y() + 1.55, a.m.z() + p.yaw.get().sin() * 0.55);
            if p.first.get() || (s[2] as f64) < 0.5 { s = arr![cx + 60., cy + 40., 1.]; }
            if p.breath.get() < 19.5 {
                self.u.ring(s[0], s[1], 26., 6., (p.breath.get() / 20.) as f32, 0xff6ac8ff_u32 as i32, 0x90141a20_u32 as i32);
            }
        }
        self.effects(28., h - 120., &p.lore);
        let next: Str = self.g.next_goal();
        let vow: Ref<quests::Quest> = self.g.quests.tracked.get();
        let gy: f32 = under;
        if open {} else if !self.awards.is_empty() { self.award(gy, dt); } else if self.goal_t.get() > 0. {
            self.goal_t.sub(dt);
            self.u.alpha.set(min(1., self.goal_t.get() * 2.) as f32);
            let gw: f32 = self.u.width(&self.goal_text.get(), 20., 0) + 60.;
            self.u.panel(26., gy, gw, 38., 12., Hud::INK, Hud::TEAL, 1.5);
            self.u.ring(46., gy + 19., 8., 8., 1., Hud::TEAL, Hud::TEAL);
            self.u.text(&self.goal_text.get(), 64., gy + 26., 20., Hud::TEAL, 0., 0);
            self.u.alpha.set(1.);
        } else if !vow.is_null() { self.promise(&vow, 26., gy); } else if !next.is_null() {
            let gw: f32 = self.u.width(&next, 18., 0) + 48.;
            self.u.rect(26., gy, gw, 32., 10., 0x90121920_u32 as i32);
            self.u.rect(38., gy + 12., 8., 8., 2., Hud::GOLD);
            self.u.text(&next, 56., gy + 22., 18., Hud::CREAM, 0., 0);
        }
        if self.g.opt.show_fps.get() {
            self.u.label(&say!(&s!("%.0f fps   GPU %.1f ms   %.0f%% scale   %d creatures   %d chunks"), self.fps_show.get(), self.g.R.gpu_ms.get(),
                self.g.R.scale_now.get() * 100., self.g.mobs.size(), self.g.world.peek().loaded.get()), 30., h - 24., 17., Hud::CREAM, 0., 0);
        }
        // hotbar or build bar
        self.u.veil.set(self.g.ease.shown.get());
        let S: f32 = 62.;
        let gap: f32 = 7.;
        let bw: f32 = 9. * S + 8. * gap;
        let bx: f32 = cx - bw / 2.;
        let by: f32 = h - S - 24.;
        let tool: Ref<items::Tool> = p.tool();
        if self.g.build.on.get() { self.build_bar(cx, h); } else {
            if !self.g.creative.get() {
                self.learned(bx, by - 14., bw, &p.growth);
                self.bars(bx, by - 41., bw);
            } else {
                self.u.label(&s!("Creative    ∞ HP    ∞ Stamina    ∞ Mana    ∞ XP    ∞ EP"), cx, by - 17., 18., Hud::GOLD, 0.5, 0);
            }
            for i in 0..9 {
                let on: bool = i == p.slot.get();
                self.slot(bx + i as f32 * (S + gap), by - (if on { 5 } else { 0 }) as f32, S, &p.bag.s[i].clone(), on);
                self.u.text(&cat!(i + 1), bx + i as f32 * (S + gap) + 8., by + 17. - (if on { 5 } else { 0 }) as f32, 13.,
                    if on { Hud::GOLD } else { 0x90f4ead2_u32 as i32 }, 0., 0);
            }
            if !tool.is_null() && !tool.weapon.gun.peek().is_null() {
                let gun: Ref<Gun> = tool.weapon.gun.get();
                let s: Str = if gun.reloading.get() >= 0. { s!("Reloading") } else {
                    cat!(gun.loaded.get(), " / ", if self.g.creative.get() { s!("∞") } else {
                        cat!(p.bag.count(if tool.type_.get() == items::Type::SCATTER { Items::SHELLS } else { Items::SHOT }))
                    })
                };
                self.u.label(&s, bx + bw + 26., by + 42., 30., if gun.loaded.get() == 0 { Hud::RED } else { Hud::CREAM }, 0., 0);
            }
        }
        let hs: Ref<items::Stack> = p.held();
        if hs != self.last_held.get() {
            self.last_held.set(hs.clone());
            self.held_t.set(1.8);
        }
        self.held_t.sub(dt);
        self.style_t.sub(dt);
        if self.style_t.get() > 0. && !self.style.peek().is_null() {
            self.u.alpha.set(min(1., self.style_t.get() * 2.) as f32);
            self.u.label(&self.style.peek().name, cx, by - 110., 30., Hud::GOLD, 0.5, 1);
            self.u.label(&self.style.peek().about, cx, by - 82., 18., Hud::CREAM, 0.5, 0);
            self.u.alpha.set(1.);
        } else if self.held_t.get() > 0. && !hs.is_null() && !self.g.build.on.get() {
            self.u.alpha.set(min(1., self.held_t.get() * 2.) as f32);
            let ly: f32 = if p.growth.open.get() > 0 && !self.g.creative.get() { by - 106. } else { by - 78. };
            self.u.label(&hs.name(), cx, ly, 22., Hud::name_color(&hs), 0.5, 0);
            if !tool.is_null() && f.weapon.peek().kind.get() != weapon::Kind::FISTS {
                self.u.label(&cat!(f.style().name, if tool.weapon.kind.get().styles.len() > 1 { s!("   F: change style") } else { s!("") }), cx, ly - 26., 16.,
                    Hud::GOLD, 0.5, 0);
            }
            self.u.alpha.set(1.);
        }
        // spell and magic power, left of the hotbar
        self.spell_t.sub(dt);
        if !p.spell.get().is_null() && !self.g.build.on.get() {
            let sp: Spell = p.spell.get();
            let r: f32 = 33.;
            let sx: f32 = bx - r - 34.;
            let sy: f32 = by + S / 2.;
            let can: bool = p.mana.get() >= sp.mana.get();
            self.u.panel(sx - r, sy - r, r * 2., r * 2., r, Hud::INK2, 0, 0.);
            self.u.ring(sx, sy, r + 4., 3., 1., if can { 0xff5fb2ff_u32 as i32 } else { 0x605fb2ff }, 0);
            self.u.icon(self.g.gear.icon_1(sp.book()), sx - 23., sy - 23., 46., if can { 0xffffffff_u32 as i32 } else { 0x80ffffff_u32 as i32 });
            let rest: f64 = p.rests[sp.ordinal()];
            if rest > 0. {
                self.u.panel(sx - r + 2., sy - r + 2., r * 2. - 4., r * 2. - 4., r, 0xa0101820_u32 as i32, 0, 0.);
                self.u.ring(sx, sy, r - 3., 4., (1. - rest / p.resting(sp)) as f32, sp.rarity.get().argb(), 0x40ffffff);
                if rest > 0.9 { self.u.label(&cat!(rest.ceil() as i32), sx, sy + 9., 25., Hud::CREAM, 0.5, 0); }
            }
            self.u.label(&s!("[Cast]"), sx, sy + r + 19., 15., Hud::GOLD, 0.5, 0);
            if self.spell_t.get() > 0. {
                self.u.alpha.set(min(1., self.spell_t.get() * 2.) as f32);
                self.u.label(&cat!(sp.title, if p.knows[sp.ordinal()] > 1 { cat!(" ", Player::st().ROMAN[p.knows[sp.ordinal()]].clone()) } else { s!("") }), sx
                    + r, sy - r - 16., 20., sp.rarity.get().argb(), 1., 0);
                self.u.alpha.set(1.);
            }
        }
        self.cards(bx - 210., by + S / 2., &p.perks);
        self.u.veil.set(1.);
        self.senses(&p.perks);
        if !open && !a.dead() { p.radial.draw(&self.u, cx, cy); }
        // names of precious things on the ground
        if !open {
            for d in self.g.drops.iter() {
                let q: i32 = Rarity::of_stack(d.s.peek()).ordinal();
                let dd: f64 = (d.x() - a.m.x()).abs() + (d.z() - a.m.z()).abs();
                if dd > (if q > 2 { 26 } else if q > 0 { 12 } else { 5 }) as f64 || q == 0 && dd > 5. { continue; }
                let s: Arr<f32> = self.project(d.x(), d.y() + 0.75, d.z());
                if (s[2] as f64) < 0.4 { continue; }
                self.u.alpha.set(min(1., ((if q > 2 { 26 } else if q > 0 { 12 } else { 5 }) as f64 - dd) / 2.) as f32);
                self.u.label(&cat!(if d.s.peek().n.get() > 1 { cat!(d.s.peek().n.get(), " ") } else { s!("") }, d.s.peek().name()), s[0], s[1],
                    (if q > 0 { 18 } else { 15 }) as f32, Hud::name_color(d.s.peek()), 0.5, 0);
                self.u.alpha.set(1.);
            }
        }
        if !open && !a.dead() && self.g.opt.names.get() && !self.g.build.on.get() { self.names(cx, dt); }
        // Marks are gameplay information, independent of the NPC nameplate setting.
        if !open && !a.dead() {
            for m in self.g.mobs.look() {
                if m.marked() <= 0. || m.dead() || m.dist(&a) > 60. { continue; }
                let s = self.project(m.m.x(), m.m.y() + m.m.h() + 0.32, m.m.z());
                if s[2] > 0.3 {
                    let (x,y) = (s[0],s[1]);
                    self.u.ring(x,y,8.,4.,1.,0xcf0a101b_u32 as i32,0);
                    self.u.ring(x,y,7.,2.,min(1.,m.marked() as f32 / 6.),Hud::GOLD,0xa26a5431_u32 as i32);
                    self.u.rect(x-2.,y-2.,4.,4.,2.,Hud::GOLD);
                }
            }
        }
        if !p.lock.peek().is_null() && !open {
            let o: Ref<Actor> = p.lock.get();
            let s: Arr<f32> = self.project(o.m.x(), o.m.y() + o.m.h() * 0.62, o.m.z());
            if s[2] as f64 > 0.3 {
                let r: f32 = rt::names::max(15., min(46., 150. * rt::names::max(o.m.w(), 0.35) / rt::names::max(1.5, s[2] as f64))) as f32
                    + 2. * (self.g.clock.get() * 5.).sin() as f32;
                let c: i32 = p.lock_tint();
                for i in 0..4 {
                    let dx: f32 = (if i == 0 { -1 } else if i == 1 { 1 } else { 0 }) as f32;
                    let dy: f32 = (if i == 2 { -1 } else if i == 3 { 1 } else { 0 }) as f32;
                    for j in 0..4 {
                        let z: f32 = 7. - j as f32 * 1.6;
                        let q: f32 = r + (j * 3) as f32;
                        self.u.rect(s[0] + dx * q - (if dx == 0. { z } else { 1.8 }), s[1] + dy * q - (if dy == 0. { z } else { 1.8 }),
                            if dx == 0. { z * 2. } else { 3.6 }, if dy == 0. { z * 2. } else { 3.6 }, 1.5, if j == 0 { 0xb0101418_u32 as i32 } else { c });
                    }
                }
            }
        }
        // crosshair, prompt and target
        if !a.dead() && !open {
            self.hit_t.sub(dt);
            let gun: bool = !tool.is_null() && !tool.weapon.gun.peek().is_null();
            let sp: f32 = if gun {
                (tool.weapon.gun.peek().cone(f.aiming.get(), hypot(a.m.vx(), a.m.vz()) / 5.) / (self.g.cam.fov.get() / 2.).tan() * h as f64 / 2.) as f32 + 7.
            } else { 0. };
            if gun {
                for i in 0..4 {
                    let x: f32 = if i == 0 { -sp - 11. } else if i == 1 { sp } else { -1.5 };
                    let y: f32 = if i == 2 { -sp - 11. } else if i == 3 { sp } else { -1.5 };
                    self.u.rect(cx + x - 1., cy + y - 1., ((if i < 2 { 11 } else { 3 }) + 2) as f32, ((if i < 2 { 3 } else { 11 }) + 2) as f32, 2.,
                        0x80000000_u32 as i32);
                    self.u.rect(cx + x, cy + y, (if i < 2 { 11 } else { 3 }) as f32, (if i < 2 { 3 } else { 11 }) as f32, 1.5, Hud::CREAM);
                }
            }
            self.u.rect(cx - 3.5, cy - 3.5, 7., 7., 3.5, 0x90000000_u32 as i32);
            self.u.rect(cx - 2.2, cy - 2.2, 4.4, 4.4, 2.2, if !p.facing.peek().is_null() && p.facing.peek().foe() { Hud::RED } else { Hud::CREAM });
            if self.hit_t.get() > 0. {
                for i in 0..4 {
                    for k in 0..4 {
                        let r: f32 = (11 + k * 3) as f32;
                        let sx: f32 = (if i & 1 == 0 { -1 } else { 1 }) as f32;
                        let sy: f32 = (if i & 2 == 0 { -1 } else { 1 }) as f32;
                        self.u.rect(cx + sx * r - 1.8, cy + sy * r - 1.8, 3.6, 3.6, 1.8,
                            if self.crit.get() { 0xffffd25a_u32 as i32 } else { 0xffffffff_u32 as i32 });
                    }
                }
            }
            if p.progress.get() > 0. { self.u.ring(cx, cy, 17., 4., p.progress.get() as f32, Hud::CREAM, 0x60000000); }
            if !p.prompt.peek().is_null() {
                let pw: f32 = self.u.width(&p.prompt.get(), 18., 0) + 28.;
                let py: f32 = if !p.held().is_null() && p.held().id.get() == Items::BOW || p.morph.active() || p.riding.mounted() || !p.facing.peek().is_null()
                    && !p.facing.peek().horse.peek().is_null() { cy - 102. } else { cy + 44. };
                self.u.rect(cx - pw / 2., py, pw, 32., 10., Hud::INK2);
                self.u.text(&p.prompt.get(), cx, py + 22., 18., Hud::CREAM, 0.5, 0);
            }
        }
        let t: Ref<Actor> = if !p.lock.peek().is_null() { p.lock.get() } else if self.target_t.get() > 0. { self.target.get() } else if !p.facing.peek().is_null() && p.facing.peek().foe() { p.facing.get().up_to::<Actor>().clone() } else { Ref::NULL };
        self.target_t.sub(dt);
        if !t.is_null() && !(t.dead() && t.die_age() > 1.2) {
            let mut u8: Ref<Mob> = Default::default();
            let boss: bool = t.kind.get() == actor::Kind::GOLEM || t.bind_to(&mut u8) && u8.role() == Dungeon::BOSS;
            let tw: f32 = (if boss { 620 } else { 320 }) as f32;
            let tx: f32 = cx - tw / 2.;
            let ty: f32 = 34.;
            let mut u9: Ref<Mob> = Default::default();
            let n: Str = if t.bind_to(&mut u9) && !u9.name.peek().is_null() { u9.name.get() } else { Facts::pretty(t.kind.get()) };
            self.u.label(&n, cx, ty + 4., (if boss { 28 } else { 22 }) as f32, Hud::CREAM, 0.5, 1);
            self.u.panel(tx, ty + 14., tw, 14., 7., Hud::INK, 0x80d9b468_u32 as i32, 1.2);
            let share: f64 = rt::names::max(0., t.hp() / t.max());
            if t != self.shown_for.get() {
                self.shown_for.set(t.clone());
                self.lag.set(share);
            }
            self.lag.add((share - self.lag.get()) * min(1., dt * 3.));
            self.u.rect(tx + 2., ty + 16., ((tw - 4.) as f64 * rt::names::max(share, self.lag.get())) as f32, 10., 5., 0xffe8c06a_u32 as i32);
            self.u.rect(tx + 2., ty + 16., ((tw - 4.) as f64 * share) as f32, 10., 5., 0xffd8483c_u32 as i32);
        }
        self.minimap(w, dt);
        self.feed(w, h, dt);
        if self.toast_t.get() > 0. {
            self.toast_t.sub(dt);
            self.u.alpha.set(min(1., self.toast_t.get() * 2.) as f32);
            let tw: f32 = self.u.width(&self.toast.get(), 21., 0) + 44.;
            self.u.panel(cx - tw / 2., h * 0.70, tw, 42., 14., Hud::INK, 0x60d9b468, 1.2);
            self.u.text(&self.toast.get(), cx, h * 0.70 + 28., 21., Hud::CREAM, 0.5, 0);
            self.u.alpha.set(1.);
        }
        if self.word_t.get() > 0. {
            self.word_t.sub(dt);
            self.u.alpha.set(min(1., self.word_t.get() * 3.) as f32);
            self.u.label(&self.word.get(), cx, h * 0.32, 40., 0xffbfe8ff_u32 as i32, 0.5, 1);
            self.u.alpha.set(1.);
        }
        if self.banner_t.get() >= 0. {
            self.banner_t.add(dt);
            let k: f32 = (min(1., self.banner_t.get() * 1.6) * min(1., rt::names::max(0., 4. - self.banner_t.get()) * 1.2)) as f32;
            if self.banner_t.get() > 4. { self.banner_t.set(-1.); }
            self.u.alpha.set(k);
            let tw: f32 = self.u.width(&self.title.get(), 62., 1);
            self.u.label(&self.title.get(), cx, h * 0.235, 62., Hud::CREAM, 0.5, 1);
            self.u.rect(cx - tw * 0.32, h * 0.235 + 18., tw * 0.64, 2., 1., Hud::GOLD);
            self.u.label(&self.sub.get(), cx, h * 0.235 + 48., 23., Hud::GOLD, 0.5, 0);
            self.u.alpha.set(1.);
        }
    }
    /// The chosen ability and the guardian spirit, left of the spell.
    pub fn cards(&self, x: f32, y: f32, q: &Ref<Perks>) {
        if self.g.build.on.get() { return; }
        let r: f32 = 29.;
        for i in 0..2 {
            let k: Perk = if i == 0 { q.art.get() } else { q.guardian.get() };
            if k.is_null() { continue; }
            let mut cx: f32 = if self.g.player.peek().spell.get().is_null() { x + 143. } else { x + 57. };
            if i == 1 { cx -= (if q.art.get().is_null() { 0 } else { 82 }) as f32; }
            let c: i32 = if i == 0 { k.rarity.get().argb() } else { Spirit::color(k) };
            let rest: f64 = if i == 0 { q.rest[k.ordinal()] } else { q.spirit.waits() };
            let all: f64 = if i == 0 { Perks::resting(k) } else { rt::names::max(1., rest) };
            self.u.panel(cx - r, y - r, r * 2., r * 2., r, Hud::INK2, 0, 0.);
            self.u.ring(cx, y, r + 4., 3., 1., if rest > 0. { c & 0xffffff | 0x60000000 } else { c }, 0);
            self.paintings.badge(&self.u, q, k, cx, y, r, if rest > 0. && i == 0 { 0x80ffffff_u32 as i32 } else { 0xffffffff_u32 as i32 });
            if rest > 0. && i == 0 {
                self.u.ring(cx, y, r - 3., 4., (1. - rest / all) as f32, c, 0x40ffffff);
                if rest > 0.9 { self.u.label(&cat!(rest.ceil() as i32), cx, y + 9., 24., Hud::CREAM, 0.5, 0); }
            }
            self.u.label(&(if i == 0 { s!("[Ability]") } else { s!("[Spirit]") }), cx, y + r + 19., 15., Hud::GOLD, 0.5, 0);
        }
    }
    /// Ores that shimmer through the rock.
    pub fn senses(&self, q: &Ref<Perks>) {
        if !q.has(Perk::ORE_SENSE) { return; }
        for o in q.ores.look() {
            let s: Arr<f32> = self.project(o[0], o[1], o[2]);
            if (s[2] as f64) < 0.4 { continue; }
            let d: f64 = (Actor::sq(o[0] - self.g.cam.x.get()) + Actor::sq(o[1] - self.g.cam.y.get()) + Actor::sq(o[2] - self.g.cam.z.get())).sqrt();
            let z: f32 = (230. / rt::names::max(2., d)) as f32;
            let a: f32 = (0.45 + 0.25 * (self.g.clock.get() * 3. + o[0] * 2. + o[2]).sin()) as f32;
            let c: i32 = o[3] as i32 & 0xffffff;
            self.u.rect(s[0] - z * 0.5, s[1] - z * 0.5, z, z, z * 0.5, c | ((a * 90.) as i32) << 24);
            self.u.rect(s[0] - z * 0.16, s[1] - z * 0.16, z * 0.32, z * 0.32, z * 0.16, c | ((a * 255.) as i32) << 24);
        }
    }
    // Experience as a thin line above the hotbar, with the level at its left end.
    /// Enchantment Points, at the right end of the belt.
    pub fn points(&self, x: f32, y: f32, q: &Ref<Growth>) {
        let s: Str = cat!(q.ep.get() as i32, " EP");
        let t: f32 = self.u.width(&s, 17., 1) + 20.;
        self.u.panel(x, y - 13., t, 30., 10., Hud::INK, 0x80b98aff_u32 as i32, 1.2);
        self.u.text(&s, x + t / 2., y + 8., 17., Hud::EP, 0.5, 1);
        if q.ep_t.get() > 0. && q.ep_gained.get() >= 0.95 {
            self.u.alpha.set(min(1., q.ep_t.get() * 2.) as f32);
            self.u.label(&cat!("+", q.ep_gained.get() as i32), x + t + 10., y + 8., 17., Hud::EP, 0., 1);
            self.u.alpha.set(1.);
        }
    }
    pub fn learned(&self, x: f32, y: f32, w: f32, q: &Ref<Growth>) {
        self.points(x + w + 10., y, q);
        let coins: i32 = self.g.player.peek().bag.purse.get();
        self.u.panel(x + w + 10., y - 51., self.u.width(&cat!("", coins), 17., 1) + 42., 29., 10., Hud::INK, 0x90deb46b_u32 as i32, 1.);
        self.u.icon(self.g.gear.icon(&items::Stack::new_2(Items::PESO, rt::names::max(1, coins))), x + w + 10., y - 50., 28., -1);
        self.u.label(&cat!("", coins), x + w + 41., y - 29., 17., 0xffffd887_u32 as i32, 0., 1);
        self.learned_shown.set(self.learned_shown.get() + (q.share() - self.learned_shown.get()) * 0.12);
        if q.share() < self.learned_shown.get() - 0.02 { self.learned_shown.set(q.share()); }
        self.u.rect(x, y, w, 5., 2.5, 0x90141a20_u32 as i32);
        let f: f32 = self.learned_shown.get() as f32 * w;
        if f > 1. { self.u.rect(x, y, rt::names::max(5., f), 5., 2.5, Hud::GOLD); }
        let s: Str = cat!(q.level.get());
        self.u.panel(x - 46., y - 13., 36., 30., 10., Hud::INK, 0x80d9b468_u32 as i32, 1.2);
        self.u.text(&s, x - 28., y + 9., 20., Hud::GOLD, 0.5, 1);
        if q.gained_t.get() > 0. && q.gained.get() >= 0.95 {
            self.u.alpha.set(min(1., q.gained_t.get() * 2.) as f32);
            let e: Str = cat!("+", rt::names::round(q.gained.get()), " experience");
            let t: f32 = self.u.width(&e, 17., 0) + 24.;
            self.u.panel(x + w - t, y - 68., t, 28., 9., Hud::INK, 0, 0.);
            self.u.text(&e, x + w - 12., y - 48., 17., Hud::GOLD, 1., 0);
            self.u.alpha.set(1.);
        }
        if q.open.get() > 0 {
            self.u.alpha.set((0.75 + 0.25 * (self.g.clock.get() * 4.).sin()) as f32);
            let e: Str = s!("[Level]   Choose what your new level brings");
            self.u.panel(x, y - 68., self.u.width(&e, 17., 0) + 24., 28., 9., Hud::INK, Hud::GOLD, 1.4);
            self.u.text(&e, x + 12., y - 48., 17., 0xffffe08a_u32 as i32, 0., 0);
            self.u.alpha.set(1.);
        }
    }
    pub fn build_bar(&self, cx: f32, h: f32) {
        let b: Ref<Build> = self.g.build.clone();
        let S: f32 = 104.;
        let gap: f32 = 6.;
        let w: f32 = Build::st().MODES.len() as f32 * (S + gap) - gap;
        let x: f32 = cx - w / 2.;
        let y: f32 = h - 66.;
        for i in 0..Build::st().MODES.len() {
            let on: bool = i == b.mode.get();
            self.u.panel(x + i as f32 * (S + gap), y, S, 44., 10., if on { 0xe02c4a4e_u32 as i32 } else { Hud::INK2 }, if on { Hud::TEAL } else { 0x50d9b468 },
                if on { 2.4 } else { 1.2 });
            self.u.text(&cat!("[Slot", i + 1, "]  ", Build::st().MODES[i].clone()), x + i as f32 * (S + gap) + S / 2., y + 28., 17.,
                if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 0);
        }
        let py: f32 = y - 84.;
        self.u.panel(cx - 330., py, 660., 74., 14., Hud::INK, 0x60d9b468, 1.2);
        if b.mode.get() != Build::PLAN && b.mode.get() != Build::REMOVE { self.u.icon(self.g.gear.icon_1(b.mat.get()), cx - 320., py + 7., 60.,
            0xffffffff_u32 as i32); }
        self.u.text(&b.info.get(), cx - 250., py + 31., 21., if b.enough.get() { Hud::CREAM } else { Hud::RED }, 0., 0);
        let help: Str = match b.mode.get() {
            Build::PLAN => { s!("[Wheel]: next plan   [Shape]: turn   [Attack]: build") }
            Build::ROOM | Build::WALL => { s!("Two clicks   [Wheel]: height   [Extra] + [wheel]: material") }
            Build::ROOF => { s!("Two clicks   [Shape]: turn ridge   [Wheel]: material") }
            Build::REMOVE => { s!("Two clicks take away everything between") }
            _ => {
                cat!("[Shape]: ", Build::st().SHAPES[b.shape.get()].to_lower_case(), "   [Wheel]: material",
                    if b.mode.get() == Build::BLOCK { s!("") } else { s!("   Two clicks") })
            }
        };
        self.u.text(&cat!(help, "   [Undo]: undo   [Build]: done"), cx - 250., py + 57., 16., Hud::DIM, 0., 0);
    }
    pub fn feed(&self, w: f32, h: f32, dt: f64) {
        let mut y: f32 = h * 0.56;
        for i in (0..=self.got.size() - 1).rev() {
            let q: Ref<Got> = self.got.get(i);
            q.t.sub(dt);
            if q.t.get() <= 0. {
                self.got.remove_at(i);
                continue;
            }
            self.u.alpha.set(min(1., q.t.get() * 2.) as f32);
            let s: Str = cat!(if q.s.peek().n.get() > 1 { cat!(q.s.peek().n.get(), " ") } else { s!("") }, q.s.peek().name());
            let tw: f32 = self.u.width(&s, 19., 0);
            self.u.rect(w - tw - 84., y - 20., tw + 62., 40., 12., 0x90121920_u32 as i32);
            self.u.icon(self.g.gear.icon(&q.s.get()), w - 62., y - 18., 36., 0xffffffff_u32 as i32);
            self.u.text(&s, w - 72., y + 7., 19., Hud::name_color(q.s.peek()), 1., 0);
            y -= 45.;
        }
        self.u.alpha.set(1.);
    }
    // ---- the map texture holds 1024 x 1024 m around the player and wraps
    pub fn chart(&self) {
        if self.g.world.peek().is_null() { return; }
        let mut n: i32 = 0;
        let mut b: Buf = Default::default();
        for c in self.g.world.peek().all().iter() {
            if c.state.get() != Chunk::READY || n >= 24 { continue; }
            let k: i64 = Chunk::key(c.cx.get() & 31, c.cz.get() & 31);
            if self.mapped.get(&k) == c { continue; }
            self.mapped.put_quiet(k, c.clone());
            if b.is_null() { b = Buf::new_big(32 * 32 * 4); }
            b.clear();
            for i in 0..1024 { b.put(c.map[i * 3]).put(c.map[i * 3 + 1]).put(c.map[i * 3 + 2]).put(255_i32 as i8); }
            b.flip();
            Gl::gl_texture_sub_image2_d(self.map.get(), 0, (c.cx.get() & 31) * 32, (c.cz.get() & 31) * 32, 32, 32, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
            n += 1;
        }
    }
    pub fn minimap(&self, w: f32, dt: f64) {
        let r: f32 = 88.;
        let cx: f32 = w - r - 30.;
        let cy: f32 = r + 30.;
        let span: f64 = 90.;
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.draw_5(cx, cy, r, span, true);
        let mins: i32 = (self.g.time.get() * 24. * 60.) as i32;
        self.u.ring(cx, cy, r + 7., 4., self.g.time.get() as f32, if self.g.sky.day.get() as f64 > 0.4 { 0xffffd070_u32 as i32 } else { 0xff8aa4e8_u32 as i32 }, 0x90141a20_u32 as i32);
        self.u.label(&say!(&s!("Day %d   %02d:%02d"), self.g.day.get(), mins / 60, mins % 60), cx, cy + r + 32., 18., Hud::CREAM, 0.5, 0);
        let b: i32 = self.g.world.peek().biome(a.m.x(), a.m.z());
        if b >= 0 { self.u.label(&Gen::st().BIOMES[b].clone(), cx, cy + r + 53., 17., 0xffffe2a6_u32 as i32, 0.5, 0); }
        self.u.label(&(if !self.g.here.peek().is_null() { self.g.here.peek().name.get() } else { self.g.region.get() }), cx, cy + r + 73., 16., Hud::CREAM,
            0.5, 0);
        let lair: Arr<f64> = self.g.player.peek().trinkets.points();
        if !lair.is_null() {
            let dx: f64 = lair[0] - a.m.x();
            let dz: f64 = lair[1] - a.m.z();
            let d: f64 = hypot(dx, dz);
            let q: f64 = min(1., d / span) * (r - 8.) as f64 / rt::names::max(1e-6, d);
            let X: f32 = cx + (dx * q) as f32;
            let Y: f32 = cy + (dz * q) as f32;
            self.u.rect(X - 6., Y - 6., 12., 12., 6., 0xffe05a48_u32 as i32);
            self.u.rect(X - 2.5, Y - 2.5, 5., 5., 2.5, 0xffffe8c0_u32 as i32);
            self.u.label(&cat!("Lair ", Hud::far(d)), cx, cy - r - 12., 15., 0xffff9a80_u32 as i32, 0.5, 0);
        }
        if !self.g.mark.peek().is_null() {
            let dx: f64 = self.g.mark.peek()[0] - a.m.x();
            let dz: f64 = self.g.mark.peek()[1] - a.m.z();
            let d: f64 = hypot(dx, dz);
            let q: f64 = min(1., d / span) * (r - 8.) as f64 / rt::names::max(1e-6, d);
            self.star(cx + (dx * q) as f32, cy + (dz * q) as f32, 9.);
            self.u.label(&Hud::far(d), cx, cy + r + 93., 15., 0xffff9a48_u32 as i32, 0.5, 0);
            if d < 12. {
                self.g.mark.set(Arr::NULL);
                self.g.toast(&s!("You have arrived"));
            }
        }
    }
    /// A small sign at the top: what this is, the tool it needs (green when it is in hand), or what kind of creature stands there.
    pub fn names(&self, cx: f32, dt: f64) {
        let p: Ref<Player> = self.g.player.get();
        let now: Any = p.seen();
        let foe_bar: bool = !p.lock.peek().is_null() || self.target_t.get() > 0. || !p.facing.peek().is_null() && p.facing.peek().foe();
        self.seen_t.sub(dt);
        if foe_bar {
            self.seen_t.set(0.);
            return;
        }
        if !now.is_null() {
            self.seen_t.set(0.35);
            let t: Ref<items::Tool> = p.tool();
            if !p.facing.peek().is_null() {
                let m: Ref<Mob> = p.facing.get();
                self.seen_icon.set(if m.kind.get().drops.len() > 0 && !Tame::own(m.up_to::<Actor>()) { m.kind.get().drops[0] } else { 0 });
                self.seen_mark.set(0);
                let folk: bool = m.kind.get() == actor::Kind::FOLK;
                self.seen_name.set(if !m.name.peek().is_null() { m.name.get() } else { Tame::kind(&m) });
                self.seen_note.set(if !m.tame.peek().is_null() {
                    if m.tame.peek().stay.get() { s!("Waits here for you") } else { cat!("Your ", Tame::kind(&m).to_lower_case()) }
                } else if m.slumber() > 0. { s!("Fast asleep") } else if m.is_a::<Pet>() { s!("Your companion") } else if folk {
                    if m.years.get() > 0 { cat!(m.job().title, ", ", m.years.get(), " years old") } else { m.job().title.clone() }
                } else { Facts::mood(&m, p.crouch.get()) });
            } else {
                let mut d: Ref<decor::Thing> = Default::default();
                if now.bind_to(&mut d) {
                    self.seen_name.set(d.s.peek().name());
                    self.seen_icon.set(if !d.s.peek().tool.peek().is_null() || !d.s.peek().wear.peek().is_null() { 0 } else { d.s.peek().id.get() });
                    self.seen_mark.set(0);
                    self.seen_note.set(s!("Decoration"));
                } else {
                    let v: i32 = now.take::<i32>();
                    let id: i32 = Blocks::what(v);
                    self.seen_name.set(cat!(Facts::name(v), if Build::building(id) && Blocks::st().KIND[id] as i32 == Blocks::K_CUBE as i32
                        && Blocks::shape(v) != 0 { Hud::shape_label(v) } else { s!("") }));
                    let got: Arr<i32> = Facts::given(v);
                    self.seen_icon.set(if !Items::st().DEF[id].is_null() { id } else if got.len() > 0 { got[0] } else { 0 });
                    self.seen_mark.set(if self.g.creative.get() { 0 } else { Facts::suits(id, &t) + 1 });
                    let gives: Str = if got.len() > 0 && got[0] != id { Facts::gives(v) } else { s!("") };
                    self.seen_note.set(if self.g.creative.get() { gives.clone() } else {
                        cat!(Facts::brief(id), if gives.is_empty() || gives.len() > 34 { s!("") } else { cat!("   gives ", gives) })
                    });
                }
            }
        }
        if self.seen_t.get() <= 0. || self.seen_name.peek().is_null() { return; }
        let w: f32 = rt::names::max(self.u.width(&self.seen_name.get(), 19., 0), self.u.width(&self.seen_note.get(), 15., 0)
            + (if self.seen_mark.get() > 0 { 18 } else { 0 }) as f32) + (if self.seen_icon.get() > 0 { 66 } else { 32 }) as f32;
        let x: f32 = cx - w / 2.;
        let y: f32 = 26.;
        let a: f32 = self.u.alpha.get();
        self.u.alpha.set(a * min(1., self.seen_t.get() * 5.) as f32);
        self.u.panel(x, y, w, 50., 12., Hud::INK, 0x60d9b468, 1.2);
        let mut tx: f32 = x + 16.;
        if self.seen_icon.get() > 0 {
            self.u.icon(self.g.gear.icon_1(self.seen_icon.get()), x + 9., y + 6., 38., 0xffffffff_u32 as i32);
            tx = x + 54.;
        }
        self.u.text(&self.seen_name.get(), tx, y + 22., 19., Hud::CREAM, 0., 0);
        if self.seen_mark.get() > 0 {
            self.u.rect(tx, y + 32., 9., 9., 4.5, if self.seen_mark.get() == 3 { 0xff8ee04e_u32 as i32 } else if self.seen_mark.get() == 2 { Hud::GOLD } else { Hud::RED });
            tx += 16.;
        }
        self.u.text(&self.seen_note.get(), tx, y + 41., 15., if self.seen_mark.get() == 1 { 0xfff0a090_u32 as i32 } else { Hud::DIM }, 0., 0);
        self.u.alpha.set(a);
    }
    pub fn far(d: f64) -> Str {
        if d < 1000. { cat!(rt::names::round(d / 10.) * 10, " m") } else { say!(&s!("%.1f km"), d / 1000.) }
    }
    /// A golden mark over everyone who needs something, a green one where a promise can be kept.
    pub fn asks(&self) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        for m in self.g.mobs.look() {
            if m.life.peek().is_null() || m.dead() || m.trust() < 0. || m.dist(&a) > 34. || self.g.talking.get() == *m { continue; }
            let q: Ref<quests::Quest> = self.g.quests.at(m);
            let done: bool = !q.is_null() && self.g.quests.here(m, &q);
            if !q.is_null() && !done || q.is_null() && self.g.quests.offer(m).is_null() { continue; }
            let s: Arr<f32> = self.project(m.m.x(), m.m.y() + m.m.h() + 0.62 + 0.05 * (self.g.clock.get() * 2.4 + (m.npc_key() % 7) as f64).sin(), m.m.z());
            if (s[2] as f64) < 0.3 { continue; }
            let k: f32 = rt::names::max(0.55, min(1.15, 9. / rt::names::max(3., m.dist(&a)))) as f32;
            let r: f32 = 15. * k;
            let y: f32 = s[1] - (if m.dist(&a) < 9. { 34 } else { 8 }) as f32;
            let c: i32 = if done { Hud::GREEN } else { 0xffffc845_u32 as i32 };
            self.u.glow(s[0] - r * 2., y - r * 2., r * 4., c & 0xffffff, 0.7, self.g.clock.get());
            self.u.panel(s[0] - r, y - r, r * 2., r * 2., r, 0xe0182026_u32 as i32, c, 2.4 * k);
            if done { self.u.rect(s[0] - r * 0.38, y - r * 0.38, r * 0.76, r * 0.76, r * 0.38, c); } else {
                self.u.rect(s[0] - 2.2 * k, y - 8.5 * k, 4.4 * k, 10.5 * k, 2.2 * k, c);
                self.u.rect(s[0] - 2.4 * k, y + 4.2 * k, 4.8 * k, 4.8 * k, 2.4 * k, c);
            }
        }
    }
    /// The promise the hero follows: what, and how far it is.
    pub fn promise(&self, q: &Ref<quests::Quest>, x: f32, y: f32) {
        let mut t: Str = self.g.quests.task(q);
        let to: Arr<f64> = self.g.quests.to(q);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if !to.is_null() {
            let d: f64 = hypot(to[0] - a.m.x(), to[1] - a.m.z());
            if d > 40. { t = cat!(t, cat!(", ", Hud::far(d))); }
        }
        let w: f32 = rt::names::max(self.u.width(&q.ask.get().title, 18., 1), self.u.width(&t, 16., 0)) + 48.;
        let ok: bool = self.g.quests.ready(q);
        self.u.rect(x, y, w, 52., 10., 0x90121920_u32 as i32);
        self.u.panel(x + 13., y + 21., 10., 10., 5., if ok { Hud::GREEN } else { 0xffffc845_u32 as i32 }, 0, 0.);
        self.u.text(&q.ask.get().title, x + 32., y + 22., 18., Hud::CREAM, 0., 1);
        self.u.text(&t, x + 32., y + 42., 16., if ok { Hud::GREEN } else { Hud::GOLD }, 0., 0);
    }
    /// Potions at work, each with the time it still lasts.
    pub fn shape_label(v: i32) -> Str {
        let name: Str = Shapes::name(Blocks::shape(v));
        if name.is_null() { s!("") } else { cat!(", ", name.to_lower_case()) }
    }
    pub fn effects(&self, mut x: f32, y: f32, l: &Ref<Lore>) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let time: Arr<f64> = arr![a.poison(), a.bleeding(), a.burning(), a.frozen(), a.webbed(), a.stun()];
        let labels: Arr<Str> = arr![cat!("Poison", if a.poisoned_by.peek().is_empty() { s!("") } else { cat!(" from ", a.poisoned_by.get()) }), s!("Bleeding"),
            s!("Burning"), s!("Frozen"), s!("Webbed"), s!("Stunned")];
        let icons: Arr<i32> = arr![Items::VENOMFANG, Items::FANG, Blocks::TORCH, Blocks::ICE, Props::WEB, Items::BONES];
        let mut row: f32 = y - 48.;
        if !self.attacker.peek().is_null() && self.incoming.get() > self.g.clock.get() {
            let dx: f64 = self.attacker.peek().m.x() - a.m.x();
            let dz: f64 = self.attacker.peek().m.z() - a.m.z();
            let angle: f64 = Actor::wrap(dx.atan2(-dz) - self.g.player.peek().yaw.get());
            let text: Str = cat!(Epitaph::called(self.attacker.peek().up_to::<Actor>()),
                if angle.abs() > 2.36 { s!(" behind you") } else if angle.abs() < 0.78 { s!(" ahead") } else if angle > 0. { s!(" on your right") } else { s!(" on your left") });
            self.u.panel(x, row, self.u.width(&text, 16., 0) + 26., 36., 12., Hud::INK, 0x99ec764f_u32 as i32, 1.);
            self.u.text(&text, x + 13., row + 24., 16., 0xffff926e_u32 as i32, 0., 0);
            row -= 40.;
        } else { self.attacker.set(Ref::NULL); }
        for i in 0..time.len() {
            if time[i] > 0. {
                let text: Str = cat!(labels[i].clone(), "   ", time[i].ceil() as i32, "s");
                self.u.panel(x, row, self.u.width(&text, 16., 0) + 54., 36., 12., Hud::INK, 0x99e69a60_u32 as i32, 1.);
                self.u.icon(self.g.gear.icon_1(icons[i]), x + 4., row + 3., 30., -1);
                self.u.text(&text, x + 39., row + 24., 16., if i == 0 { 0xffb7ee81_u32 as i32 } else { Hud::CREAM }, 0., 0);
                row -= 40.;
            }
        }
        if l.rested.get() > 0. {
            let r: f32 = 23.;
            self.u.panel(x, y, r * 2., r * 2., r, Hud::INK2, 0, 0.);
            self.u.ring(x + r, y + r, r + 2., 3.5, (l.rested.get() / Lore::REST) as f32, 0xffffd880_u32 as i32, 0x40ffffff);
            self.u.icon(self.g.gear.icon_1(Blocks::BED), x + 7., y + 6., 32., 0xffffffff_u32 as i32);
            self.u.label(&Journal::clock(l.rested.get()), x + r, y + r * 2. + 18., 14., Hud::CREAM, 0.5, 0);
            x += 58.;
        }
        for b in Brew::st().ALL.iter() {
            if !l.on(b) { continue; }
            let t: f64 = l.left(b);
            let r: f32 = 23.;
            if t < 6. { self.u.alpha.set((0.55 + 0.45 * (self.g.clock.get() * 8.).sin()) as f32); }
            self.u.panel(x, y, r * 2., r * 2., r, Hud::INK2, 0, 0.);
            self.u.ring(x + r, y + r, r + 2., 3.5, min(1., t / b.lasts.get()) as f32, 0xff000000_u32 as i32 | b.color.get(), 0x40ffffff);
            self.u.icon(self.g.gear.icon_1(b.item()), x + 7., y + 6., 32., 0xffffffff_u32 as i32);
            self.u.label(&Journal::clock(t), x + r, y + r * 2. + 18., 14., Hud::CREAM, 0.5, 0);
            self.u.alpha.set(1.);
            x += 58.;
        }
    }
    pub fn w(&self) -> f32 { self.u.w.get() }
    pub fn high(&self) -> f32 { self.u.h.get() }
    /// A drop-shaped sign with a white rim that hangs over a place in the world.
    pub fn sign(&self, x: f32, y: f32, r: f32, c: i32, alpha: f32) {
        self.u.alpha.set(alpha);
        self.u.panel(x - r, y - r, r * 2., r * 2., r, c, 0xffffffff_u32 as i32, 2.);
        self.u.rect(x - r * 0.3, y - r * 0.3, r * 0.6, r * 0.6, r * 0.3, 0xffffffff_u32 as i32);
        self.u.rect(x - 1., y + r + 1., 2., 5., 1., 0xd0ffffff_u32 as i32);
        self.u.alpha.set(1.);
    }
    pub fn small(&self, t: &Str, x: f32, y: f32, alpha: f32) {
        self.u.alpha.set(alpha);
        self.u.label(t, x, y, 16., Hud::CREAM, 0.5, 0);
        self.u.alpha.set(1.);
    }
    pub fn star(&self, x: f32, y: f32, s: f32) {
        self.u.panel(x - s, y - s, s * 2., s * 2., s, 0xffff8a30_u32 as i32, 0xffffffff_u32 as i32, 2.);
        self.u.rect(x - s * 0.3, y - s * 0.3, s * 0.6, s * 0.6, s * 0.3, 0xffffffff_u32 as i32);
    }
    pub fn draw_5(&self, cx: f32, cy: f32, r: f32, mut span: f64, round: bool) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        let mut k: f32 = (r as f64 / span) as f32;
        self.u.panel(cx - r - 3., cy - r - 3., r * 2. + 6., r * 2. + 6., if round { r + 3. } else { 18. }, 0xff1a2228_u32 as i32, Hud::GOLD, 2.5);
        if self.g.caverns.deep.get() {
            let half: f64 = span * 0.5;
            self.g.caverns.want(x, z, half, a.m.y());
            k *= 2.;
            span = half;
            self.g.caverns.show(&self.u, cx - r, cy - r, r * 2., if round { r } else { 16. }, x, z, half);
        } else {
            self.u.picture(cx - r, cy - r, r * 2., r * 2., if round { r } else { 16. }, ((x - span) / Hud::MAP as f64) as f32,
                ((z - span) / Hud::MAP as f64) as f32, ((x + span) / Hud::MAP as f64) as f32, ((z + span) / Hud::MAP as f64) as f32, 0xffffffff_u32 as i32);
        }
        for m in self.g.mobs.look() {
            if m.dead() { continue; }
            let dx: f64 = m.m.x() - x;
            let dz: f64 = m.m.z() - z;
            if if round { dx * dx + dz * dz > span * span * 0.92 } else { rt::names::max(dx.abs(), dz.abs()) > span * 0.98 } { continue; }
            let foe: bool = m.foe();
            let pet: bool = Tame::own(m.up_to::<Actor>());
            if foe && m.target().is_null() && hypot(dx, dz) > 30. { continue; }
            let c: i32 = if foe { Hud::RED } else if m.kind.get() == actor::Kind::FOLK { Hud::TEAL } else if pet { 0xffff9ec4_u32 as i32 } else { 0xffe8dcc0_u32 as i32 };
            let s: f32 = if foe || pet || m.kind.get() == actor::Kind::FOLK { 7. } else { 4.5 };
            self.u.rect(cx + dx as f32 * k - s / 2. - 1., cy + dz as f32 * k - s / 2. - 1., s + 2., s + 2., s, 0xa0000000_u32 as i32);
            self.u.rect(cx + dx as f32 * k - s / 2., cy + dz as f32 * k - s / 2., s, s, s / 2., c);
        }
        if self.g.player.peek().perks.has(Perk::NOSE) {
            for q in self.g.player.peek().perks.chests.look() {
                let dx: f64 = q[0] - x;
                let dz: f64 = q[1] - z;
                if if round { dx * dx + dz * dz > span * span * 0.92 } else { rt::names::max(dx.abs(), dz.abs()) > span * 0.98 } { continue; }
                self.u.panel(cx + dx as f32 * k - 5., cy + dz as f32 * k - 4., 10., 8., 2., 0xffe0a040_u32 as i32, 0xff3a2408_u32 as i32, 1.6);
            }
        }
        for q in self.g.marks.pins().iter() {
            let mut dx: f64 = q.x.get() - x;
            let mut dz: f64 = q.z.get() - z;
            let d: f64 = hypot(dx, dz);
            let lim: f64 = span * 0.9;
            let tomb: bool = q.is_a::<marks::Grave>();
            if d > lim {
                if !tomb { continue; }
                dx *= lim / d;
                dz *= lim / d;
            }
            let s: f32 = (if tomb { 6 } else { 5 }) as f32;
            self.u.panel(cx + dx as f32 * k - s, cy + dz as f32 * k - s, s * 2., s * 2., if tomb { 3. } else { s }, q.argb(), 0xff182028_u32 as i32, 1.6);
        }
        let mut hx: f64 = self.g.player.peek().spawn_x.get() - x;
        let mut hz: f64 = self.g.player.peek().spawn_z.get() - z;
        let hd: f64 = hypot(hx, hz);
        let lim: f64 = span * 0.93;
        if hd > lim {
            hx *= lim / hd;
            hz *= lim / hd;
        }
        self.u.panel(cx + hx as f32 * k - 6., cy + hz as f32 * k - 6., 12., 12., 3., 0xff5a8ae0_u32 as i32, 0xffffffff_u32 as i32, 1.5);
        for i in (0..=3).rev() {
            let q: f32 = i as f32 * 5.;
            let s: f32 = 10. - i as f32 * 2.;
            self.u.rect(cx + self.g.player.peek().yaw.get().sin() as f32 * q - s / 2. - 1.2,
                cy - self.g.player.peek().yaw.get().cos() as f32 * q - s / 2. - 1.2, s + 2.4, s + 2.4, s, 0xb0000000_u32 as i32);
        }
        for i in (0..=3).rev() {
            let q: f32 = i as f32 * 5.;
            let s: f32 = 10. - i as f32 * 2.;
            self.u.rect(cx + self.g.player.peek().yaw.get().sin() as f32 * q - s / 2., cy - self.g.player.peek().yaw.get().cos() as f32 * q - s / 2., s, s,
                s / 2., 0xffffffff_u32 as i32);
        }
    }
    pub fn fps(&self) -> f64 { self.fps_show.get() }
}

#[derive(Default)]
#[repr(C)]
pub struct Got {
    pub s: Var<Ref<items::Stack>>,
    pub t: Var<f64>,
}
impl rt::Obj for Got {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 269, name: "hp.Hud$Got", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.s, to); }
}
#[allow(dead_code)]
impl Got {
    pub fn new() -> Ref<Got> {
        let it = Ref::<Got>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Award {
    pub badge: Ref<Achievement>,
    pub pays: bool,
}
impl rt::Obj for Award {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 270, name: "hp.Hud$Award", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.badge, to); }
    fn same_(&self, o: &Self) -> Option<bool> { Some(rt::Key::same(&self.badge, &o.badge) && rt::Key::same(&self.pays, &o.pays)) }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.badge)), rt::Key::hash(&self.pays)))
    }
}
#[allow(dead_code)]
impl Award {
    pub fn new(badge: &Ref<Achievement>, pays: bool) -> Ref<Award> { Ref::new(Award { badge: badge.clone(), pays }) }
}

