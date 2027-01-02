//! The grimoire (docs/GRIMOIRE.md): how each spell behaves, looks and sounds. The casting and the flying bolts are in magic.rs, the pictures in vfx.rs.
//! Each school keeps to its own two or three colours.
#[allow(unused_imports)]
use crate::prelude::*;
use crate::hp::vfx::{looped, Card, Stand, Vfx};

const FIRE_HOT: i32 = 0xffffe6b0_u32 as i32;
const FIRE: i32 = 0xffff8a28_u32 as i32;
const FIRE_DEEP: i32 = 0xffc0341c_u32 as i32;
const FROST: i32 = 0xffeefaff_u32 as i32;
const ICE: i32 = 0xff96d4ff_u32 as i32;
const SLATE: i32 = 0xffb4c4d6_u32 as i32;
const STORM: i32 = 0xffffffff_u32 as i32;
const CYAN: i32 = 0xff78e4ff_u32 as i32;
const INDIGO: i32 = 0xff7a6cff_u32 as i32;
const GOLD: i32 = 0xffffd478_u32 as i32;
const EMERALD: i32 = 0xff86eeaa_u32 as i32;
const SILVER: i32 = 0xffe6f6ee_u32 as i32;
const VIOLET: i32 = 0xff9048ff_u32 as i32;
const MAGENTA: i32 = 0xffe456d6_u32 as i32;

/// Something a spell keeps doing after it was cast.
#[derive(Clone)]
pub struct Work {
    pub s: Spell,
    pub by: Ref<Actor>,
    pub foe: Ref<Actor>,
    pub at: [f64; 3],
    pub dir: [f64; 3],
    pub age: f64,
    pub life: f64,
    /// Seconds until it next hurts or flickers.
    pub next: f64,
    pub power: f64,
    /// Who it has struck already, for what strikes each only once.
    pub cut: Vec<Ref<Actor>>,
}
fn arr3(p: &Arr<f64>) -> [f64; 3] { [p[0], p[1], p[2]] }
fn plus(p: [f64; 3], x: f64, y: f64, z: f64) -> [f64; 3] { [p[0] + x, p[1] + y, p[2] + z] }
fn along(p: [f64; 3], d: [f64; 3], k: f64) -> [f64; 3] { [p[0] + d[0] * k, p[1] + d[1] * k, p[2] + d[2] * k] }
fn alpha(col: i32, a: f64) -> i32 { col & 0xffffff | ((255. * a.clamp(0., 1.)) as i32) << 24 }

#[allow(dead_code)]
impl Magic {
    /// How long the charge lasts before a spell leaves the hand.
    pub fn windup(s: Spell) -> f64 {
        match s {
            Spell::FLAMES | Spell::FROSTBITE | Spell::SPARKS | Spell::BOLT | Spell::FIREBOLT => 0.15,
            Spell::THUNDERBOLT => 0.45,
            Spell::STARFALL | Spell::VOID_RIFT | Spell::TEMPEST => 0.4,
            Spell::STILLNESS | Spell::FROSTRING | Spell::MEND | Spell::STONESKIN | Spell::WISP | Spell::SUNBURST | Spell::TURN_UNDEAD
            | Spell::ICE_STORM => 0.28,
            _ => 0.18,
        }
    }
    /// Is it cast with raised arms?
    pub fn overhead(s: Spell) -> bool {
        matches!(s, Spell::STARFALL | Spell::STILLNESS | Spell::FROSTRING | Spell::MEND | Spell::STONESKIN | Spell::WISP | Spell::TEMPEST
            | Spell::FLAME_CLOAK | Spell::FROST_CLOAK | Spell::LIGHTNING_CLOAK | Spell::SUNBURST | Spell::TURN_UNDEAD | Spell::THUNDERBOLT
            | Spell::FAST_HEAL | Spell::DETECT_LIFE)
    }
    /// The colour of a school, the picture that gathers in the hand and the light it gives.
    fn school(s: Spell) -> (i32, &'static str, [f64; 3]) {
        match s {
            Spell::FIREBALL | Spell::FIREBOLT | Spell::FLAMES | Spell::FLAME_CLOAK | Spell::FIRE_WALL | Spell::FIRE_RUNE | Spell::STARFALL => {
                (FIRE, "fire_burst", [3.2, 1.6, 0.5])
            }
            Spell::ICE_LANCE | Spell::FROSTBITE | Spell::ICE_STORM | Spell::FROST_CLOAK | Spell::ICE_WALL | Spell::FROST_RUNE | Spell::FROSTRING => {
                (ICE, "ice_shatter", [0.9, 2.0, 3.0])
            }
            Spell::BOLT | Spell::CHAIN | Spell::TEMPEST | Spell::LIGHTNING_BOLT | Spell::SPARKS | Spell::LIGHTNING_CLOAK | Spell::STORM_RUNE
            | Spell::THUNDERBOLT => (CYAN, "lightning_orb", [1.4, 2.4, 3.8]),
            Spell::MEND | Spell::FAST_HEAL | Spell::RADIANT_WARD | Spell::SUNBURST | Spell::TURN_UNDEAD | Spell::PURIFY | Spell::STILLNESS => {
                (GOLD, "healing_spiral", [2.6, 2.1, 0.9])
            }
            Spell::GALE | Spell::GALE_PUSH | Spell::WHIRLWIND_DASH => (SILVER, "wind_ring", [1.2, 1.8, 1.6]),
            Spell::STONESKIN => (0xffd8c4a0_u32 as i32, "arcane_circle", [1.6, 1.3, 0.9]),
            Spell::DETECT_LIFE | Spell::TELEKINESIS => (0xff70f0dc_u32 as i32, "arcane_circle", [0.8, 2.4, 2.1]),
            _ => (VIOLET, "void_burst", [1.8, 0.7, 3.2]),
        }
    }
    /// Anticipation: a circle in the casting hand that tightens as the power gathers.
    pub fn charge(&self, s: Spell, by: &Ref<Actor>, time: f64) {
        let (col, orb, light) = Magic::school(s);
        let h = arr3(&by.hand(1, by.model.peek().scale.get() * by.scale()));
        let off = [h[0] - by.m.x(), h[1] - by.m.y() + 0.08, h[2] - by.m.z()];
        self.vfx.card(Card::new("arcane_circle", Stand::Face, off).on(by).color(col).size(0.62, 0.20).turn(0., 7.).life(time + 0.08).fade(time * 0.5, 0.75));
        let glow = match orb { "lightning_orb" => "lightning_orb", "arcane_circle" | "wind_ring" => "lightning_orb white", q => q };
        self.vfx.card(Card::new(glow, Stand::Face, off).on(by).color(if glow == "lightning_orb white" { col } else { -1 }).size(0.06, 0.28).turn(0., -4.)
            .life(time + 0.08).fade(time * 0.7, 0.8));
        self.vfx.lamp_on(by, off[1], light, 5., time + 0.1);
        if time > 0.3 { Vfx::sound(&self.g, h, &[("spell_soft", 0.5, 1.5, 0.)]); }
    }
    /// A picture on the ground.
    pub fn decal(&self, name: &'static str, p: [f64; 3], from: f64, to: f64, col: i32, life: f64, spin: f64) {
        self.vfx.card(Card::new(name, Stand::Flat, plus(p, 0., 0.12, 0.)).size(from, to).color(col).life(life).turn(0., spin).fade(0.06, 0.4));
    }
    pub fn face(&self, name: &'static str, p: [f64; 3], from: f64, to: f64, col: i32, life: f64) {
        self.vfx.card(Card::new(name, Stand::Face, p).size(from, to).color(col).life(life).turn(self.g.rnd.next_double() * 6.28, 0.6));
    }
    /// A few sparks that drift and die.
    fn motes(&self, p: [f64; 3], n: i32, spread: f64, speed: f64, col: i32, fall: f64) {
        self.g.fx.burst(Fx::SPARK, n, p[0], p[1], p[2], spread, speed, 0.07, 0.8, col, 3., fall);
    }
    fn floor_at(&self, x: f64, y: f64, z: f64) -> f64 {
        let f = self.g.world.peek().floor(x, y + 1.2, z);
        if f < 0. { y } else { f }
    }
    fn foes(&self, by: &Ref<Actor>, p: [f64; 3], r: f64) -> Vec<Ref<Actor>> {
        let mut out = Vec::new();
        for o in self.all().iter() {
            if o.dead() || !self.g.hostile(by, &o) { continue; }
            let dy = p[1] - (o.m.y() + o.m.h() * 0.5);
            if hypot(o.m.x() - p[0], o.m.z() - p[2]) - o.m.w() <= r && dy.abs() <= r.max(1.6) + o.m.h() * 0.5 { out.push(o); }
        }
        out
    }
    /// Hurts one foe, pushing it away from a point.
    fn hurt(&self, by: &Ref<Actor>, o: &Ref<Actor>, from: [f64; 3], damage: f64, push: f64, lift: f64, gem: i32, heavy: bool) {
        let (dx, dz) = (o.m.x() - from[0], o.m.z() - from[2]);
        let h = hypot(dx, dz) + 1e-6;
        self.harm(by, o, damage, dx / h, dz / h, push, lift, gem, heavy);
    }
    /// A tick of something that lasts. It hurts without the white flash of a blow, which would have no time to fade.
    fn graze(&self, by: &Ref<Actor>, o: &Ref<Actor>, from: [f64; 3], damage: f64, push: f64, lift: f64) {
        let was = o.hurt();
        self.hurt(by, o, from, damage, push, lift, 0, false);
        o.set_hurt(max(was, 0.1));
    }
    /// Sets alight, for about t seconds. Only when the fire has burnt down: each time it is lit anew the game counts a fresh burn, with its
    /// harm and its flash.
    fn burn(o: &Ref<Actor>, t: f64) {
        if o.burning() < t * 0.5 { o.set_burning(t + 0.4); }
    }
    fn freeze(o: &Ref<Actor>, t: f64) { o.set_frozen(max(o.frozen(), t)); }
    fn undead(o: &Ref<Actor>) -> bool {
        let mut m: Ref<Mob> = Default::default();
        o.bind_to(&mut m) && Mob::side_kind(m.kind.get()) == 2
    }
    fn shake_near(&self, p: [f64; 3], v: f64) {
        let a = self.g.player.peek().a.clone();
        self.g.shake(v * max(0., 1. - hypot(p[0] - a.m.x(), p[2] - a.m.z()) / 30.));
    }
    /// The release and linger of a fire burst of radius r.
    pub fn bloom(&self, p: [f64; 3], r: f64) {
        let ground = self.floor_at(p[0], p[1], p[2]);
        self.face("fire_burst", plus(p, 0., r * 0.2, 0.), r * 0.5, r * 1.7, -1, 0.5);
        self.vfx.card(Card::new("fire_burst", Stand::Face, plus(p, 0., r * 0.3, 0.)).size(r * 0.3, r * 1.1).color(FIRE_HOT).turn(2.1, -0.8).life(0.4).after(0.06));
        if p[1] - ground < r { self.decal("wind_ring", [p[0], ground, p[2]], 0.6, r * 2.4, alpha(0xffc88a, 0.75), 0.45, 0.); }
        self.vfx.card(Card::new("fire_embers", Stand::Upright, plus(p, 0., 0.5, 0.)).size(r * 0.45, r * 0.8).vel(0., 0.55, 0.).life(1.3).after(0.18).fade(0.15, 0.25));
        self.motes(plus(p, 0., 0.3, 0.), 14, 0.3, 5.5, FIRE, 5.);
        self.g.fx.burst(Fx::PUFF, 6, p[0], p[1] + 0.3, p[2], 0.5, 1.4, 0.7, 1.1, 0x70402820, 0., -0.7);
        self.vfx.lamp(plus(p, 0., 0.5, 0.), [5.5, 2.8, 0.9], 8. + r * 3., 0.6);
        Vfx::sound(&self.g, p, &[("spell_boom", 0.85, 1.15, 0.), ("fire", 0.8, 0.8, 0.04), ("crumble", 0.5, 0.75, 0.12), ("hiss", 0.35, 0.7, 0.35)]);
    }
    /// Ice breaking apart, of radius r.
    pub fn shatter(&self, p: [f64; 3], r: f64) {
        self.face("ice_shatter", p, r * 0.5, r * 1.6, -1, 0.5);
        self.vfx.card(Card::new("ice_shatter", Stand::Face, plus(p, 0., r * 0.15, 0.)).size(r * 0.3, r * 0.9).color(alpha(0x96d4ff, 0.8)).turn(1.3, 0.4)
            .life(0.7).after(0.05));
        for _ in 0..6 {
            self.g.fx.add(Fx::PUFF, p[0] + self.g.rnd.next_gaussian() * r * 0.3, p[1], p[2] + self.g.rnd.next_gaussian() * r * 0.3, 0., 0.25, 0., 0.4, 1.3,
                0x60d8f0ff, 0.7, 0., 1.);
        }
        self.motes(p, 12, 0.2, 4., ICE, 9.);
        self.vfx.lamp(p, [0.9, 2.2, 3.4], 6. + r * 2., 0.4);
        Vfx::sound(&self.g, p, &[("break_glass", 0.7, 1.15, 0.), ("spell_frost", 0.7, 1.05, 0.02), ("glitter", 0.45, 0.85, 0.14)]);
    }
    /// A bolt out of the sky, struck twice, with its ring on the ground.
    pub fn sky_strike(&self, p: [f64; 3], size: f64) {
        let top = plus(p, self.g.rnd.next_gaussian() * 1.6, 11. + size * 2., self.g.rnd.next_gaussian() * 1.6);
        self.vfx.card(Card::new("lightning_bolt", Stand::Column, top).to(p).size(0.55 + size * 0.25, 0.55 + size * 0.25).life(0.3).fade(0., 0.85).glow(2.4));
        self.vfx.card(Card::new("lightning_bolt", Stand::Column, top).to(p).size(0.35 + size * 0.2, 0.35 + size * 0.2).life(0.36).after(0.2).fade(0., 0.85)
            .color(CYAN).glow(2.2));
        self.decal("lightning_ring", p, size * 0.8, size * 3.2, -1, 0.55, 0.);
        self.face("lightning_orb", plus(p, 0., 0.4, 0.), size * 1.2, size * 0.3, -1, 0.35);
        self.motes(plus(p, 0., 0.2, 0.), 10, 0.2, 5., CYAN, 8.);
        self.vfx.lamp(plus(p, 0., 1., 0.), [3.2, 4., 6.], 12. + size * 6., 0.16);
        self.vfx.lamp_after(plus(p, 0., 1., 0.), [2.2, 2.8, 5.], 10. + size * 6., 0.3, 0.19);
        Vfx::sound(&self.g, p, &[("spell_bolt", 0.8, 0.7, 0.), ("spell_thunder", 0.8, 1.05, 0.03), ("hiss", 0.3, 1.4, 0.3)]);
    }
    /// An arc between two points. A long one runs in three crooked pieces, which also show when looked along.
    pub fn arc(&self, a: [f64; 3], b: [f64; 3], thick: f64, col: i32, life: f64, wait: f64) {
        let name = if col == -1 { "lightning_arc" } else { "lightning_arc white" };
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let n = if len > 3. { 3 } else { 1 };
        let bend = min(len * 0.05, 0.55);
        let mut from = a;
        for i in 1..=n {
            let to = if i == n { b } else {
                plus(along(a, d, i as f64 / n as f64), self.g.rnd.next_gaussian() * bend, bend * (0.6 + self.g.rnd.next_double()),
                    self.g.rnd.next_gaussian() * bend)
            };
            self.vfx.card(Card::new(name, Stand::Beam, from).to(to).size(thick, thick * 0.7).color(col).life(life).after(wait)
                .turn(self.g.rnd.next_double(), 3.).fade(0., 0.4).flicker(0.35).glow(2.2));
            from = to;
        }
    }
    /// The nearest point on the ground to where the caster looks, no farther than reach.
    fn spot(&self, by: &Ref<Actor>, at: &Arr<f64>, reach: f64) -> [f64; 3] {
        let (dx, dz) = (at[0] - by.m.x(), at[2] - by.m.z());
        let l = hypot(dx, dz) + 1e-6;
        let k = min(l, reach);
        let (x, z) = (by.m.x() + dx / l * k, by.m.z() + dz / l * k);
        [x, self.floor_at(x, if l <= reach { at[1] } else { by.m.y() }, z), z]
    }
    fn begin(&self, s: Spell, by: &Ref<Actor>, at: [f64; 3], dir: [f64; 3], life: f64, power: f64) -> Work {
        Work { s, by: by.clone(), foe: Ref::NULL, at, dir, age: 0., life, next: 0., power, cut: Vec::new() }
    }
    fn keep(&self, w: Work) {
        let mut l = self.works.borrow_mut();
        // casting it again starts it anew; runes and walls may stand three at a time
        let many = matches!(w.s, Spell::FIRE_RUNE | Spell::FROST_RUNE | Spell::STORM_RUNE | Spell::FIRE_WALL | Spell::ICE_WALL);
        let same: Vec<usize> = (0..l.len()).filter(|&i| l[i].s == w.s && l[i].by == w.by).collect();
        if same.len() >= if many { 3 } else { 1 } { l.remove(same[0]); }
        l.push(w);
    }
    /// Casts one of the spells from the fifteenth on, from the point o along d towards at.
    pub fn invoke(&self, s: Spell, by: &Ref<Actor>, o: [f64; 3], d: [f64; 3], at: &Arr<f64>, power: f64) -> bool {
        let feet = [by.m.x(), by.m.y(), by.m.z()];
        let chest = plus(feet, 0., by.m.h() * 0.65, 0.);
        let flat = {
            let l = hypot(d[0], d[2]) + 1e-6;
            [d[0] / l, 0., d[2] / l]
        };
        match s {
            Spell::FIREBOLT => {
                self.shoot(s, by, o[0], o[1], o[2], d[0] * 40., d[1] * 40., d[2] * 40., 1.4, power, 0.14);
                self.face("fire_slash", along(o, d, 0.5), 0.35, 0.9, -1, 0.18);
                Vfx::sound(&self.g, o, &[("spell_fire", 0.55, 1.6, 0.), ("swing", 0.6, 1.5, 0.), ("fire", 0.4, 1.4, 0.08)]);
            }
            Spell::SHADOW_BOLT => {
                self.shoot(s, by, o[0], o[1], o[2], d[0] * 30., d[1] * 30., d[2] * 30., 1.8, power, 0.2);
                self.face("void_burst", along(o, d, 0.4), 0.9, 0.2, -1, 0.22);
                Vfx::sound(&self.g, o, &[("spell_blink", 0.5, 0.6, 0.), ("spell_wind", 0.5, 0.7, 0.), ("hiss", 0.4, 0.5, 0.1)]);
            }
            Spell::FLAMES | Spell::FROSTBITE | Spell::SPARKS => {
                let mut w = self.begin(s, by, o, d, 0.9, power);
                w.foe = if *by == self.g.player.peek().a { Ref::NULL } else { self.target(by, o[0], o[1], o[2], d[0], d[1], d[2], 12.) };
                self.keep(w);
                match s {
                    Spell::FLAMES => Vfx::sound(&self.g, o, &[("spell_fire", 0.7, 0.85, 0.), ("fire", 0.7, 0.7, 0.)]),
                    Spell::FROSTBITE => Vfx::sound(&self.g, o, &[("spell_frost", 0.6, 1.2, 0.), ("hiss", 0.6, 1.3, 0.)]),
                    _ => Vfx::sound(&self.g, o, &[("spell_bolt", 0.55, 1.5, 0.), ("hiss", 0.4, 1.8, 0.)]),
                }
            }
            Spell::FLAME_CLOAK | Spell::FROST_CLOAK | Spell::LIGHTNING_CLOAK => {
                self.keep(self.begin(s, by, feet, d, 12., power));
                let (col, _, light) = Magic::school(s);
                self.decal("wind_ring", feet, 0.6, 3.6, alpha(col, 0.7), 0.5, 2.);
                self.vfx.lamp_on(by, 1., light, 9., 0.7);
                match s {
                    Spell::FLAME_CLOAK => Vfx::sound(&self.g, chest, &[("spell_fire", 0.7, 0.75, 0.), ("spell_wind", 0.4, 0.8, 0.05), ("fire", 0.6, 0.9, 0.2)]),
                    Spell::FROST_CLOAK => Vfx::sound(&self.g, chest, &[("spell_frost", 0.7, 0.9, 0.), ("glitter", 0.6, 0.8, 0.05), ("bell", 0.25, 1.7, 0.2)]),
                    _ => Vfx::sound(&self.g, chest, &[("spell_bolt", 0.7, 0.8, 0.), ("spell_thunder", 0.35, 1.5, 0.05), ("hiss", 0.4, 1.6, 0.2)]),
                }
            }
            Spell::FIRE_WALL | Spell::ICE_WALL => {
                let p = self.spot(by, at, 14.);
                self.keep(self.begin(s, by, p, [flat[2], 0., -flat[0]], 8., power));
                self.decal("wind_ring", p, 1., 7., alpha(Magic::school(s).0, 0.6), 0.5, 0.);
                if s == Spell::FIRE_WALL {
                    Vfx::sound(&self.g, p, &[("spell_fire", 0.9, 0.7, 0.), ("fire", 0.8, 0.6, 0.1), ("spell_wind", 0.5, 0.7, 0.)]);
                } else {
                    Vfx::sound(&self.g, p, &[("spell_frost", 0.9, 0.75, 0.), ("creak", 0.6, 0.5, 0.05), ("crumble", 0.7, 0.8, 0.12), ("break_glass", 0.3, 0.7, 0.3)]);
                }
            }
            Spell::FIRE_RUNE | Spell::FROST_RUNE | Spell::STORM_RUNE => {
                let p = self.spot(by, at, 20.);
                self.keep(self.begin(s, by, p, flat, 60., power));
                self.decal("arcane_circle", p, 0.4, 2.2, Magic::school(s).0, 0.4, 4.);
                let tune = match s { Spell::FIRE_RUNE => 0.8, Spell::FROST_RUNE => 1.3, _ => 1.6 };
                Vfx::sound(&self.g, p, &[("clink", 0.6, tune, 0.), ("spell_soft", 0.5, tune, 0.05)]);
            }
            Spell::ICE_STORM => {
                let start = along(feet, flat, 2.5);
                self.keep(self.begin(s, by, [start[0], self.floor_at(start[0], start[1], start[2]), start[2]], flat, 4., power));
                Vfx::sound(&self.g, start, &[("spell_wind", 1., 0.8, 0.), ("spell_frost", 0.7, 0.8, 0.1), ("glitter", 0.6, 0.6, 0.5), ("spell_wind", 0.6, 1.1, 1.6)]);
            }
            Spell::LIGHTNING_BOLT => {
                let t = self.target(by, o[0], o[1], o[2], d[0], d[1], d[2], 32.);
                let end = if !t.is_null() { arr3(&t.mid()) } else {
                    let r = self.g.space.peek().ray(o[0], o[1], o[2], d[0], d[1], d[2], 32., false);
                    if r.is_null() { along(o, d, 32.) } else { [r.px.get(), r.py.get(), r.pz.get()] }
                };
                self.arc(o, end, 0.9, -1, 0.16, 0.);
                self.arc(o, end, 0.45, CYAN, 0.28, 0.05);
                self.decal("lightning_ring", [end[0], self.floor_at(end[0], end[1] - 1., end[2]), end[2]], 0.5, 2.6, -1, 0.4, 0.);
                self.face("lightning_orb", end, 1.4, 0.3, -1, 0.3);
                self.motes(end, 9, 0.15, 5., CYAN, 7.);
                self.vfx.lamp(end, [2.6, 3.4, 5.5], 12., 0.22);
                self.vfx.lamp(along(o, d, 1.), [2., 2.8, 4.5], 7., 0.12);
                if !t.is_null() {
                    self.hurt(by, &t, feet, 12. * power, 2., 0.5, 0, false);
                    self.shock(&t);
                }
                Vfx::sound(&self.g, o, &[("spell_bolt", 0.9, 1.25, 0.), ("spell_thunder", 0.35, 1.7, 0.), ("hiss", 0.35, 1.6, 0.12)]);
            }
            Spell::THUNDERBOLT => {
                let t = self.target(by, o[0], o[1], o[2], d[0], d[1], d[2], 34.);
                let p = if t.is_null() { self.spot(by, at, 30.) } else { [t.m.x(), t.m.y(), t.m.z()] };
                self.sky_strike(p, 2.4);
                self.sky_strike(p, 1.2);
                self.decal("lightning_ring", p, 2., 9., CYAN, 0.8, 0.);
                for q in self.foes(by, p, 4.) {
                    self.hurt(by, &q, p, 26. * power, 7., 3., 0, true);
                    self.shock(&q);
                    q.set_stun(max(q.stun(), 1.2));
                }
                self.shake_near(p, 0.45);
                Vfx::sound(&self.g, p, &[("spell_boom", 1., 0.55, 0.02), ("spell_thunder", 1., 0.75, 0.), ("crumble", 0.5, 0.6, 0.25), ("spell_thunder", 0.35, 0.6, 0.9)]);
            }
            Spell::FAST_HEAL => {
                by.set_hp(min(by.max(), by.hp() + 5. * power));
                self.vfx.card(Card::new("healing_spiral", Stand::Upright, [0., 1., 0.]).on(by).size(1.2, 2.3).life(0.65).vel(0., 0.35, 0.));
                self.decal("arcane_circle", feet, 2.4, 1.6, alpha(0xffd478, 0.85), 0.7, 2.5);
                self.motes(chest, 10, 0.4, 1., EMERALD, -1.);
                self.vfx.lamp_on(by, 1.2, [2.6, 2.2, 1.], 7., 0.6);
                Vfx::sound(&self.g, chest, &[("glitter", 0.7, 1.15, 0.), ("bell", 0.4, 1.5, 0.02), ("spell_soft", 0.6, 1.35, 0.08)]);
            }
            Spell::RADIANT_WARD => {
                self.ward.set(6. + power);
                self.keep(self.begin(s, by, feet, flat, 6. + power, power));
                self.vfx.lamp_on(by, 1.2, [2.4, 2.3, 1.6], 8., 0.6);
                Vfx::sound(&self.g, chest, &[("bell", 0.55, 0.9, 0.), ("spell_soft", 0.7, 1.1, 0.), ("glitter", 0.4, 1.3, 0.2)]);
            }
            Spell::SUNBURST => {
                self.vfx.card(Card::new("fire_burst white", Stand::Face, chest).size(0.6, 6.5).color(GOLD).life(0.55).turn(0.4, 0.5).glow(2.));
                self.face("fire_burst white", chest, 0.3, 2.6, -1, 0.3);
                self.decal("wind_ring", feet, 1., 11., alpha(0xffe6a8, 0.85), 0.55, 0.);
                self.decal("arcane_circle", feet, 2., 5., alpha(0xffd478, 0.7), 0.9, 1.);
                self.motes(chest, 16, 0.5, 6., GOLD, 2.);
                self.vfx.lamp(chest, [6., 4.8, 2.], 22., 0.7);
                for q in self.foes(by, feet, 5.) {
                    let k = if Magic::undead(&q) { 2. } else { 1. };
                    self.hurt(by, &q, feet, 9. * power * k, 9., 3., 0, true);
                    q.set_stun(max(q.stun(), 0.8));
                }
                self.shake_near(feet, 0.18);
                Vfx::sound(&self.g, chest, &[("bell", 0.9, 1.15, 0.), ("spell_boom", 0.45, 1.7, 0.), ("glitter", 0.7, 0.9, 0.1), ("spell_soft", 0.5, 1.4, 0.2)]);
            }
            Spell::TURN_UNDEAD => {
                self.decal("arcane_circle", feet, 1., 18., alpha(0xffd478, 0.8), 0.9, 0.7);
                self.decal("wind_ring", feet, 0.5, 16., alpha(0xffe9b0, 0.6), 0.8, -0.5);
                for i in 0..6 {
                    let a = i as f64 * 1.047;
                    self.vfx.card(Card::new("healing_spiral", Stand::Upright, plus(feet, a.sin() * 3.5, 0.8, a.cos() * 3.5)).size(0.5, 1.5).vel(0., 0.8, 0.)
                        .color(GOLD).life(1.1).after(0.08 * i as f64).fade(0.15, 0.35));
                }
                self.vfx.lamp(chest, [3.6, 3., 1.4], 18., 1.);
                for q in self.foes(by, feet, 9.) {
                    if !Magic::undead(&q) { continue; }
                    self.hurt(by, &q, feet, 6. * power, 4., 1., 0, false);
                    let mut m: Ref<Mob> = Default::default();
                    if q.bind_to(&mut m) && m.role() != Dungeon::BOSS {
                        m.bolt(by.m.x(), by.m.z(), false);
                        m.set_target(&Ref::NULL);
                    }
                    self.face("healing_spiral", arr3(&q.mid()), 0.6, 1.8, GOLD, 0.7);
                }
                Vfx::sound(&self.g, chest, &[("bell", 0.9, 0.7, 0.), ("bell", 0.6, 1.05, 0.12), ("spell_soft", 0.9, 0.7, 0.), ("spell_soft", 0.5, 1.05, 0.3)]);
            }
            Spell::GALE_PUSH => {
                let mouth = along(chest, flat, 1.4);
                self.vfx.card(Card::new("wind_slash", Stand::Face, mouth).size(0.9, 3.2).vel(flat[0] * 9., 0., flat[2] * 9.).life(0.34).glow(1.2));
                for i in 0..3 {
                    let p = along(feet, flat, 2. + i as f64 * 2.2);
                    self.vfx.card(Card::new("wind_ring", Stand::Flat, plus(p, 0., 0.15, 0.)).size(0.8, 3. + i as f64).color(alpha(0xe6f6ee, 0.8)).life(0.4)
                        .after(0.07 * i as f64));
                }
                self.vfx.card(Card::new("wind_ribbon", Stand::Beam, along(chest, flat, 1.)).to(along(chest, flat, 6.)).size(1.8, 2.4)
                    .color(alpha(0xe6f6ee, 0.6)).vel(flat[0] * 4., 0.2, flat[2] * 4.).life(0.7).after(0.05));
                for _ in 0..14 {
                    self.g.fx.add(Fx::LEAF, mouth[0], mouth[1] + self.g.rnd.next_gaussian() * 0.3, mouth[2], flat[0] * 9. + self.g.rnd.next_gaussian() * 2.,
                        self.g.rnd.next_gaussian() * 1.5, flat[2] * 9. + self.g.rnd.next_gaussian() * 2., 0.11, 1.2, 0xff7ea850_u32 as i32, 0., 3., 1.2);
                }
                for q in self.foes(by, along(feet, flat, 3.8), 3.6) { self.hurt(by, &q, feet, 3. * power, 15., 4.5, 0, true); }
                Vfx::sound(&self.g, mouth, &[("spell_wind", 1., 1.25, 0.), ("spell_boom", 0.35, 1.8, 0.), ("bigswing", 0.7, 0.7, 0.)]);
            }
            Spell::WHIRLWIND_DASH => {
                self.keep(self.begin(s, by, feet, flat, 0.32, power));
                self.vfx.card(Card::new("wind_tornado", Stand::Upright, plus(feet, 0., 1.2, 0.)).size(2.2, 3.).color(alpha(0xe6f6ee, 0.75)).life(0.5));
                self.decal("wind_ring", feet, 0.8, 3.5, alpha(0xe6f6ee, 0.8), 0.35, 0.);
                Vfx::sound(&self.g, chest, &[("spell_wind", 0.85, 1.6, 0.), ("swing", 0.8, 0.7, 0.), ("slice", 0.35, 1.5, 0.08)]);
            }
            Spell::SOUL_TRAP => {
                let t = self.target(by, o[0], o[1], o[2], d[0], d[1], d[2], 22.);
                if t.is_null() { return false; }
                let mut w = self.begin(s, by, o, d, 8., power);
                w.foe = t.clone();
                self.keep(w);
                self.face("void_burst", arr3(&t.mid()), 2., 0.6, -1, 0.4);
                Vfx::sound(&self.g, o, &[("spell_soft", 0.7, 0.55, 0.), ("spell_blink", 0.4, 0.5, 0.1), ("hiss", 0.3, 0.6, 0.3)]);
            }
            Spell::VOID_RIFT => {
                let t = self.target(by, o[0], o[1], o[2], d[0], d[1], d[2], 24.);
                let p = if t.is_null() { self.spot(by, at, 18.) } else { [t.m.x(), t.m.y(), t.m.z()] };
                self.keep(self.begin(s, by, plus(p, 0., 1.6, 0.), flat, 5., power));
                self.decal("arcane_circle", p, 0.5, 5., VIOLET, 0.8, -3.);
                Vfx::sound(&self.g, p, &[("spell_blink", 1., 0.45, 0.), ("spell_wind", 0.8, 0.45, 0.), ("slowtime", 0.45, 1.5, 0.1), ("spell_wind", 0.6, 0.5, 1.8)]);
            }
            Spell::TELEKINESIS => {
                let t = self.target(by, o[0], o[1], o[2], d[0], d[1], d[2], 16.);
                let p = if t.is_null() { self.spot(by, at, 16.) } else { arr3(&t.mid()) };
                let mut w = self.begin(s, by, p, flat, if t.is_null() { 0.8 } else { 1.5 }, power);
                w.foe = t;
                self.keep(w);
                Vfx::sound(&self.g, p, &[("spell_soft", 0.7, 1.6, 0.), ("spell_wind", 0.35, 1.7, 0.05), ("bell", 0.25, 2., 0.2)]);
            }
            Spell::DETECT_LIFE => {
                self.keep(self.begin(s, by, feet, d, 8., power));
                self.decal("wind_ring", feet, 1., 40., alpha(0x70f0c0, 0.65), 1.4, 0.);
                self.decal("wind_ring", feet, 0.5, 26., alpha(0x70f0c0, 0.45), 1.6, 0.);
                self.vfx.lamp_on(by, 1.2, [0.8, 2.4, 1.8], 10., 0.8);
                Vfx::sound(&self.g, chest, &[("clink", 0.7, 0.9, 0.), ("spell_soft", 0.5, 1.8, 0.), ("bell", 0.3, 1.6, 0.35)]);
            }
            _ => return false,
        }
        true
    }
    /// Share of a blow that gets past the radiant ward: it turns most of what comes from the front.
    pub fn warded(&self, dx: f64, dz: f64) -> f64 {
        if self.ward.get() <= 0. { return 1.; }
        let a = self.g.player.peek().yaw.get();
        let h = hypot(dx, dz);
        if h < 1e-6 || (dx * a.sin() - dz * a.cos()) / h > -0.3 { return 1.; }
        let p = self.g.player.peek().a.clone();
        self.face("arcane_circle", [p.m.x() + a.sin() * 0.9, p.m.y() + 1.15, p.m.z() - a.cos() * 0.9], 0.9, 2., GOLD, 0.25);
        Vfx::sound(&self.g, [p.m.x(), p.m.y() + 1.2, p.m.z()], &[("clink", 0.7, 0.8, 0.), ("bell", 0.3, 1.8, 0.)]);
        0.25
    }
    /// A hidden storm of strikes, for show: Tempest has already done its harm.
    pub fn tempest(&self, by: &Ref<Actor>, power: f64) {
        self.keep(self.begin(Spell::TEMPEST, by, [by.m.x(), by.m.y(), by.m.z()], [1., 0., 0.], 2.4, power));
        if *by == self.g.player.peek().a || by.dist(self.g.player.peek().a.clone().up_to::<Actor>()) < 20. { self.vfx.gloom.set(2.8); }
    }
    pub fn works_update(&self, dt: f64) {
        let mut list = std::mem::take(&mut *self.works.borrow_mut());
        list.retain_mut(|w| {
            w.age += dt;
            self.work(w, dt)
        });
        let mut now = self.works.borrow_mut();
        list.append(&mut now);
        *now = list;
    }
    /// One step of a lasting spell; false once it is over.
    fn work(&self, w: &mut Work, dt: f64) -> bool {
        let by = w.by.clone();
        if by.dead() { return false; }
        w.next -= dt;
        let tick = w.next <= 0.;
        match w.s {
            Spell::FLAMES | Spell::FROSTBITE | Spell::SPARKS => {
                let player = by == self.g.player.peek().a;
                let o = arr3(&by.hand(1, by.model.peek().scale.get() * by.scale()));
                let mut d = w.dir;
                let aim = if player { arr3(&self.g.player.peek().aim_point(12.)) } else if !w.foe.is_null() { arr3(&w.foe.mid()) } else { along(o, d, 8.) };
                let l = ((aim[0] - o[0]).powi(2) + (aim[1] - o[1]).powi(2) + (aim[2] - o[2]).powi(2)).sqrt();
                if l > 0.2 { d = [(aim[0] - o[0]) / l, (aim[1] - o[1]) / l, (aim[2] - o[2]) / l]; }
                w.at = o;
                w.dir = d;
                // held down, it goes on for as long as the magic lasts
                if player && w.age > 0.55 && Key::CAST.held(&self.g.win) && by.stun() <= 0. {
                    let p = self.g.player.peek();
                    let cost = 10. * dt;
                    if self.g.creative.get() || p.mana.get() >= cost {
                        if !self.g.creative.get() { p.mana.sub(cost); }
                        p.mana_rest.set(1.2);
                        w.life = w.life.max(w.age + 0.3);
                    }
                }
                if tick {
                    w.next += 0.25;
                    let reach = match w.s { Spell::FLAMES => 5.5, Spell::FROSTBITE => 6., _ => 8. };
                    for q in self.all().iter() {
                        if q.dead() || !self.g.hostile(&by, &q) { continue; }
                        let m = arr3(&q.mid());
                        let v = [m[0] - o[0], m[1] - o[1], m[2] - o[2]];
                        let far = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                        if far > reach + q.m.w() || (v[0] * d[0] + v[1] * d[1] + v[2] * d[2]) / far.max(0.1) < 0.86 && far > 1.4 { continue; }
                        let hurt = match w.s { Spell::FLAMES => 9., Spell::FROSTBITE => 7., _ => 8. };
                        self.graze(&by, &q, o, hurt * 0.25 * w.power, 0.4, 0.);
                        match w.s {
                            Spell::FLAMES => Magic::burn(&q, 2.),
                            Spell::FROSTBITE => Magic::freeze(&q, 2.),
                            _ => { q.set_stun(max(q.stun(), 0.12)); }
                        }
                        if w.s == Spell::SPARKS {
                            self.arc(o, m, 0.35, -1, 0.14, 0.);
                            break;
                        }
                    }
                    let (sound, pitch) = match w.s { Spell::FLAMES => ("fire", 0.75), Spell::FROSTBITE => ("hiss", 1.3), _ => ("spell_bolt", 1.9) };
                    Vfx::sound(&self.g, o, &[(sound, 0.4, pitch, 0.)]);
                }
                let end = along(o, d, 4.);
                let (_, _, light) = Magic::school(w.s);
                self.g.light(end[0], end[1], end[2], light[0], light[1], light[2], 8.);
                if w.s == Spell::FROSTBITE && self.g.rnd.next_double() < dt * 22. {
                    self.g.fx.add(Fx::PUFF, o[0] + d[0], o[1] + d[1], o[2] + d[2], d[0] * 6., d[1] * 6., d[2] * 6., 0.45, 0.7, 0x70d8f0ff, 0.7, 0., 1.);
                }
                if self.g.rnd.next_double() < dt * 20. {
                    let col = match w.s { Spell::FLAMES => FIRE, Spell::FROSTBITE => FROST, _ => CYAN };
                    self.g.fx.add(Fx::SPARK, o[0] + d[0], o[1] + d[1], o[2] + d[2], d[0] * 7. + self.g.rnd.next_gaussian(), d[1] * 7. + self.g.rnd.next_gaussian(),
                        d[2] * 7. + self.g.rnd.next_gaussian(), 0.06, 0.6, col, 4., if w.s == Spell::FLAMES { -2. } else { 3. }, 1.);
                }
            }
            Spell::FLAME_CLOAK | Spell::FROST_CLOAK => {
                w.at = [by.m.x(), by.m.y(), by.m.z()];
                if tick {
                    w.next += 0.5;
                    for q in self.foes(&by, w.at, if w.s == Spell::FLAME_CLOAK { 2.4 } else { 2.8 }) {
                        if w.s == Spell::FLAME_CLOAK {
                            self.graze(&by, &q, w.at, 2. * w.power, 0.3, 0.);
                            Magic::burn(&q, 1.5);
                        } else {
                            self.graze(&by, &q, w.at, 1.5 * w.power, 0.3, 0.);
                            Magic::freeze(&q, 1.5);
                        }
                    }
                }
                if self.g.rnd.next_double() < dt * 7. {
                    let p = plus(w.at, self.g.rnd.next_gaussian() * 0.35, 0.5 + self.g.rnd.next_double(), self.g.rnd.next_gaussian() * 0.35);
                    let col = if w.s == Spell::FLAME_CLOAK { FIRE } else { FROST };
                    self.g.fx.add(Fx::SPARK, p[0], p[1], p[2], 0., 0.7, 0., 0.05, 0.9, col, 4., if w.s == Spell::FLAME_CLOAK { -0.8 } else { 0.5 }, 1.);
                }
                let (_, _, l) = Magic::school(w.s);
                self.g.light(w.at[0], w.at[1] + 1.1, w.at[2], l[0] * 0.5, l[1] * 0.5, l[2] * 0.5, 7.);
            }
            Spell::LIGHTNING_CLOAK => {
                w.at = [by.m.x(), by.m.y(), by.m.z()];
                if tick {
                    w.next += 0.7;
                    let chest = plus(w.at, 0., 1.3, 0.);
                    let near = self.foes(&by, w.at, 4.);
                    if let Some(q) = near.iter().min_by(|a, b| a.dist(&by).total_cmp(&b.dist(&by))) {
                        self.arc(chest, arr3(&q.mid()), 0.5, -1, 0.2, 0.);
                        self.hurt(&by, q, w.at, 5. * w.power, 1., 0., 0, false);
                        self.shock(q);
                        Vfx::sound(&self.g, chest, &[("spell_bolt", 0.5, 1.5, 0.), ("hiss", 0.3, 1.7, 0.05)]);
                    } else if self.g.rnd.next_int_below(2) == 0 {
                        Vfx::sound(&self.g, chest, &[("hiss", 0.18, 1.9, 0.)]);
                    }
                }
                if self.g.rnd.next_double() < dt * 7. {
                    let a = self.g.rnd.next_double() * 6.28;
                    let from = plus(w.at, a.sin() * 0.35, 1.5, a.cos() * 0.35);
                    let to = plus(w.at, -a.cos() * 0.55, 0.5 + self.g.rnd.next_double(), a.sin() * 0.55);
                    self.arc(from, to, 0.28, -1, 0.1, 0.);
                }
                self.g.light(w.at[0], w.at[1] + 1.2, w.at[2], 0.7, 1.2, 2.2, 7.);
            }
            Spell::FIRE_WALL | Spell::ICE_WALL => {
                if tick {
                    w.next += 0.25;
                    for k in -3..=3 {
                        let p = along(w.at, w.dir, k as f64 * 0.95);
                        for q in self.foes(&by, [p[0], self.floor_at(p[0], w.at[1], p[2]) + 0.5, p[2]], 0.65) {
                            if w.s == Spell::FIRE_WALL {
                                self.graze(&by, &q, p, 2.2 * w.power, 0.3, 0.);
                                Magic::burn(&q, 2.);
                            } else {
                                self.graze(&by, &q, p, 1. * w.power, 7., 1.);
                                Magic::freeze(&q, 2.);
                            }
                        }
                    }
                    if self.g.rnd.next_int_below(3) == 0 {
                        let (sound, pitch) = if w.s == Spell::FIRE_WALL { ("fire", 0.7) } else { ("creak", 0.7) };
                        Vfx::sound(&self.g, w.at, &[(sound, 0.4, pitch, 0.)]);
                    }
                }
                let k = self.g.rnd.next_double() * 6. - 3.;
                let p = along(w.at, w.dir, k);
                if w.s == Spell::FIRE_WALL {
                    if self.g.rnd.next_double() < dt * 22. {
                        self.g.fx.add(Fx::SPARK, p[0], p[1] + 0.6, p[2], self.g.rnd.next_gaussian() * 0.3, 1.6, self.g.rnd.next_gaussian() * 0.3, 0.06, 1.1, FIRE, 4., -0.6, 0.6);
                    }
                } else if self.g.rnd.next_double() < dt * 8. {
                    self.g.fx.add(Fx::PUFF, p[0], p[1] + 0.15, p[2], 0., 0.15, 0., 0.5, 1.6, 0x50d8f0ff, 0.6, 0., 1.);
                }
                let fade = ((w.life - w.age) / 0.6).clamp(0., 1.);
                let (_, _, l) = Magic::school(w.s);
                let n = (0.5 + 0.1 * self.g.rnd.next_double()) * fade;
                for side in [-2., 2.] {
                    let q = along(w.at, w.dir, side);
                    self.g.light(q[0], q[1] + 0.9, q[2], l[0] * n, l[1] * n, l[2] * n, 9.);
                }
            }
            Spell::FIRE_RUNE | Spell::FROST_RUNE | Spell::STORM_RUNE => {
                let (_, _, l) = Magic::school(w.s);
                let glow = 0.25 + 0.08 * (w.age * 4.).sin();
                self.g.light(w.at[0], w.at[1] + 0.3, w.at[2], l[0] * glow, l[1] * glow, l[2] * glow, 4.);
                if tick {
                    w.next += 0.1;
                    if w.age > 0.8 && !self.foes(&by, plus(w.at, 0., 0.5, 0.), 1.6).is_empty() {
                        self.spring(w);
                        return false;
                    }
                }
            }
            Spell::ICE_STORM => {
                let next = along(w.at, w.dir, 3.6 * dt);
                if !self.g.world.peek().solid_at(next[0], next[1] + 1.2, next[2]) { w.at = [next[0], self.floor_at(next[0], next[1], next[2]), next[2]]; }
                if tick {
                    w.next += 0.33;
                    for q in self.foes(&by, plus(w.at, 0., 1., 0.), 2.4) {
                        self.graze(&by, &q, w.at, 2.8 * w.power, 1.2, 1.5);
                        Magic::freeze(&q, 2.);
                    }
                    Vfx::sound(&self.g, w.at, &[("glitter", 0.25, 0.7, 0.)]);
                }
                if self.g.rnd.next_double() < dt * 20. {
                    let a = self.g.rnd.next_double() * 6.28;
                    self.g.fx.add(Fx::SPARK, w.at[0] + a.sin() * 1.4, w.at[1] + self.g.rnd.next_double() * 2.5, w.at[2] + a.cos() * 1.4, a.cos() * 4., 1., -a.sin() * 4.,
                        0.08, 0.7, FROST, 2., 0., 1.);
                }
                self.g.light(w.at[0], w.at[1] + 1.4, w.at[2], 0.6, 1.4, 2.2, 9.);
            }
            Spell::TEMPEST => {
                if tick {
                    w.next += 0.3;
                    let a = self.g.rnd.next_double() * 6.28;
                    let r = 4. + self.g.rnd.next_double() * 7.;
                    let (x, z) = (w.at[0] + a.sin() * r, w.at[2] + a.cos() * r);
                    self.sky_strike([x, self.floor_at(x, w.at[1], z), z], 0.9);
                    let y = w.at[1] + 1. + self.g.rnd.next_double() * 2.5;
                    let (wx, wz) = (self.g.fx.wind_x.get(), self.g.fx.wind_z.get());
                    let l = hypot(wx, wz).max(0.1);
                    self.vfx.card(Card::new("wind_ribbon", Stand::Beam, [x, y, z]).to([x + wx / l * 3., y, z + wz / l * 3.]).size(1.7, 1.7)
                        .color(alpha(0xbcc8e8, 0.5)).vel(wx / l * 9., 0., wz / l * 9.).life(0.8).fade(0.2, 0.5));
                }
            }
            Spell::MEND => {
                w.at = [by.m.x(), by.m.y(), by.m.z()];
                self.g.light(w.at[0], w.at[1] + 1.3, w.at[2], 1.5, 1.4, 0.7, 7.);
            }
            Spell::RADIANT_WARD => {
                w.at = [by.m.x(), by.m.y(), by.m.z()];
                if by == self.g.player.peek().a {
                    // the shield stays where the player looks
                    let a = self.g.player.peek().yaw.get();
                    w.dir = [a.sin(), 0., -a.cos()];
                }
            }
            Spell::WHIRLWIND_DASH => {
                by.m.set_vx(w.dir[0] * 24.);
                by.m.set_vz(w.dir[2] * 24.);
                if by.m.vy() < 0. { by.m.set_vy(0.); }
                let p = [by.m.x(), by.m.y(), by.m.z()];
                for q in self.foes(&by, plus(p, 0., 1., 0.), 1.4) {
                    if w.cut.contains(&q) { continue; }
                    w.cut.push(q.clone());
                    self.hurt(&by, &q, p, 5. * w.power, 6., 2., 0, true);
                    q.set_stun(max(q.stun(), 0.5));
                }
                if tick {
                    w.next += 0.07;
                    let back = along(plus(p, 0., 1., 0.), w.dir, -2.4);
                    self.vfx.card(Card::new("wind_ribbon", Stand::Beam, back).to(plus(p, 0., 1., 0.)).size(1.35, 0.9).color(alpha(0xe6f6ee, 0.55)).life(0.4));
                }
            }
            Spell::SOUL_TRAP => {
                let t = w.foe.clone();
                if t.dead() {
                    let m = arr3(&t.mid());
                    self.face("void_burst", m, 0.5, 3., -1, 0.9);
                    self.arc(m, plus([by.m.x(), by.m.y(), by.m.z()], 0., 1.2, 0.), 0.7, MAGENTA, 0.5, 0.15);
                    if by == self.g.player.peek().a {
                        let p = self.g.player.peek();
                        p.mana.set(min(p.max_mana(), p.mana.get() + 30.));
                        by.set_hp(min(by.max(), by.hp() + 2.));
                        self.g.toast(&s!("Soul taken"));
                    }
                    Vfx::sound(&self.g, m, &[("spell_blink", 0.8, 0.7, 0.), ("spell_soft", 0.7, 0.45, 0.1), ("bell", 0.3, 0.55, 0.3)]);
                    return false;
                }
                if tick {
                    w.next += 0.5;
                    self.graze(&by, &t, [by.m.x(), by.m.y(), by.m.z()], 1.2 * w.power, 0., 0.);
                }
                let m = arr3(&t.mid());
                self.g.light(m[0], m[1], m[2], 1.2, 0.5, 2.2, 6.);
            }
            Spell::VOID_RIFT => {
                if tick {
                    w.next += 0.1;
                    let p = w.at;
                    for q in self.foes(&by, [p[0], p[1] - 0.6, p[2]], 7.) {
                        let (dx, dz) = (p[0] - q.m.x(), p[2] - q.m.z());
                        let far = hypot(dx, dz);
                        if far > 0.5 {
                            let pull = 5. * (1. - far / 9.);
                            q.m.set_vx(q.m.vx() * 0.5 + dx / far * pull);
                            q.m.set_vz(q.m.vz() * 0.5 + dz / far * pull);
                        }
                        if far < 2.4 && (w.age * 10.) as i32 % 5 == 0 { self.graze(&by, &q, p, 2.5 * w.power, 0., 0.); }
                    }
                }
                if self.g.rnd.next_double() < dt * 5. {
                    let a = self.g.rnd.next_double() * 6.28;
                    let from = plus(w.at, a.sin() * 4., self.g.rnd.next_gaussian() * 0.8, a.cos() * 4.);
                    self.vfx.card(Card::new("wind_ribbon", Stand::Beam, from).to(along(from, [w.at[0] - from[0], w.at[1] - from[1], w.at[2] - from[2]], 0.45))
                        .size(1., 0.5).color(alpha(0x8a50e0, 0.55)).vel((w.at[0] - from[0]) * 1.4, (w.at[1] - from[1]) * 1.4, (w.at[2] - from[2]) * 1.4).life(0.55));
                }
                let n = 0.8 + 0.2 * (w.age * 9.).sin();
                self.g.light(w.at[0], w.at[1], w.at[2], 2.2 * n, 0.8 * n, 3.6 * n, 11.);
            }
            Spell::TELEKINESIS => {
                let t = w.foe.clone();
                if t.is_null() {
                    // no foe: fallen things fly to the caster
                    for q in self.g.drops.iter() {
                        if q.show() || hypot(q.x() - w.at[0], q.z() - w.at[2]) > 5. { continue; }
                        let v = [by.m.x() - q.x(), by.m.y() + 1. - q.y(), by.m.z() - q.z()];
                        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(0.1);
                        q.set_vx(v[0] / l * 11.);
                        q.set_vy(v[1] / l * 11. + 3.);
                        q.set_vz(v[2] / l * 11.);
                    }
                    return w.age < w.life;
                }
                if t.dead() { return false; }
                let heavy = t.m.h() > 2.8 || t.m.w() > 1.1;
                if w.age < w.life && !heavy {
                    t.m.set_vx(t.m.vx() * 0.8);
                    t.m.set_vz(t.m.vz() * 0.8);
                    t.m.set_vy((w.at[1] + 1.6 - (t.m.y() + t.m.h() * 0.5)) * 5.);
                    t.m.set_ground(false);
                    t.set_stun(max(t.stun(), 0.3));
                }
                w.at = [w.at[0], w.at[1], w.at[2]];
                if w.age >= w.life {
                    let m = arr3(&t.mid());
                    self.hurt(&by, &t, [by.m.x(), by.m.y(), by.m.z()], 8. * w.power, if heavy { 7. } else { 17. }, 5., 0, true);
                    self.face("wind_slash", m, 0.8, 2.2, -1, 0.3);
                    Vfx::sound(&self.g, m, &[("spell_wind", 0.8, 1.5, 0.), ("bigswing", 0.8, 0.8, 0.)]);
                }
            }
            _ => {}
        }
        w.age < w.life
    }
    /// A rune goes off.
    fn spring(&self, w: &Work) {
        let by = w.by.clone();
        let p = w.at;
        match w.s {
            Spell::FIRE_RUNE => {
                self.bloom(plus(p, 0., 0.6, 0.), 2.6);
                for q in self.foes(&by, plus(p, 0., 0.5, 0.), 3.) {
                    self.hurt(&by, &q, p, 16. * w.power, 6., 4., 2, true);
                    Magic::burn(&q, 3.);
                }
                self.shake_near(p, 0.2);
            }
            Spell::FROST_RUNE => {
                self.shatter(plus(p, 0., 0.8, 0.), 2.4);
                self.decal("wind_ring", p, 0.8, 6.5, alpha(0x96d4ff, 0.9), 0.5, 0.);
                for q in self.foes(&by, plus(p, 0., 0.5, 0.), 3.) {
                    self.hurt(&by, &q, p, 10. * w.power, 1., 0.5, 0, false);
                    Magic::freeze(&q, 5.);
                    q.set_stun(max(q.stun(), 1.5));
                }
            }
            _ => {
                self.sky_strike(p, 1.6);
                for q in self.foes(&by, plus(p, 0., 0.5, 0.), 2.6) {
                    self.hurt(&by, &q, p, 18. * w.power, 5., 2., 0, true);
                    self.shock(&q);
                }
            }
        }
    }
    /// The pictures of everything that lasts, drawn afresh every frame.
    pub fn works_draw(&self) {
        let held = |name: &'static str, stand: Stand, at: [f64; 3], size: f64, col: i32, turn: f64, play: f64| {
            let c = Card::new(name, stand, at).size(size, size).color(col).turn(turn, 0.).fade(0., 1.).play(play);
            Vfx::show(&self.g, &c);
        };
        // below zero: the animation runs by itself
        let show = |name: &'static str, stand: Stand, at: [f64; 3], size: f64, col: i32, turn: f64| held(name, stand, at, size, col, turn, -1.);
        for w in self.works.borrow().iter() {
            // it comes in quickly and leaves slowly
            let a = (w.age / 0.18).min(1.) * ((w.life - w.age) / 0.6).clamp(0., 1.);
            let t = w.age;
            match w.s {
                Spell::FLAMES => {
                    for i in 0..12 {
                        let q = (t * 2.2 + i as f64 / 12.).fract();
                        let wob = (i as f64 * 2.4 + t * 7.).sin() * 0.6 * q;
                        let p = plus(along(w.at, w.dir, 0.6 + q * 4.6), w.dir[2] * wob, 0.15 + q * q * 0.6 + wob * 0.3, -w.dir[0] * wob);
                        let col = if q < 0.35 { -1 } else if q < 0.7 { 0xffffc890_u32 as i32 } else { 0xffe86040_u32 as i32 };
                        let name = if i % 3 == 0 { "fire_plume" } else { "fire_burst" };
                        // a burst grows and breaks apart as it travels down the stream
                        let play = if i % 3 == 0 { -1. } else { 0.24 + q * 0.6 };
                        held(name, Stand::Face, p, 0.6 + q * 1.9, alpha(col, a * (1. - q * q * 0.85)), i as f64 * 2.1 + t * if i % 2 == 0 { 3. } else { -3. }, play);
                    }
                }
                Spell::FROSTBITE => {
                    let c = Card::new("wind_ribbon", Stand::Beam, along(w.at, w.dir, 0.4)).to(along(w.at, w.dir, 5.5)).size(1.1, 1.1)
                        .color(alpha(0x96d4ff, a * 0.8)).turn(-t * 1.8, 0.).fade(0., 1.);
                    Vfx::show(&self.g, &c);
                    for i in 0..12 {
                        let q = (t * 1.8 + i as f64 / 12.).fract();
                        let wob = (i as f64 * 2.1 + t * 3.).sin() * 0.75 * q;
                        let p = plus(along(w.at, w.dir, 0.6 + q * 4.8), w.dir[2] * wob, (i as f64 * 3.7).cos() * 0.3 * q, -w.dir[0] * wob);
                        if i % 3 == 0 {
                            show("wind_ring", Stand::Face, p, 0.5 + q * 1.4, alpha(0x96d4ff, a * (1. - q) * 0.9), t * 5. + i as f64);
                        } else {
                            held("ice_shatter", Stand::Face, p, 0.25 + q * 0.85, alpha(0xeefaff, a * (1. - q * q)), t * 3. + i as f64 * 1.7, 0.1 + q * 0.75);
                        }
                    }
                }
                Spell::SPARKS => {
                    let r = Random::new((t * 22.) as i64);
                    for _ in 0..3 {
                        let end = plus(along(w.at, w.dir, 3. + r.next_double() * 3.5), r.next_gaussian() * 0.6, r.next_gaussian() * 0.45, r.next_gaussian() * 0.6);
                        let c = Card::new("lightning_arc", Stand::Beam, w.at).to(end).size(0.4, 0.4).color(alpha(0xffffff, a)).turn(r.next_double(), 0.).fade(0., 1.)
                            .glow(2.);
                        Vfx::show(&self.g, &c);
                    }
                    show("lightning_orb", Stand::Face, w.at, 0.22, alpha(0xffffff, a), t * 9.);
                }
                Spell::FLAME_CLOAK => {
                    for i in 0..4 {
                        let q = t * 2.6 + i as f64 * 1.571;
                        let p = plus(w.at, q.cos() * 0.75, 0.95 + (t * 3. + i as f64).sin() * 0.3, q.sin() * 0.75);
                        show("fire_plume", Stand::Upright, p, 0.6, alpha(0xffffff, a), (t * 7. + i as f64 * 2.).sin());
                    }
                }
                Spell::FROST_CLOAK => {
                    for i in 0..5 {
                        let q = -t * 1.9 + i as f64 * 1.257;
                        let p = plus(w.at, q.cos() * 0.8, 0.9 + (t * 2.2 + i as f64).sin() * 0.35, q.sin() * 0.8);
                        held("ice_shatter", Stand::Face, p, 0.44, alpha(0xeefaff, a), t * 1.5 + i as f64, 0.36 + 0.14 * (t * 0.7 + i as f64 * 0.2).fract());
                    }
                    show("wind_ring", Stand::Flat, plus(w.at, 0., 0.9, 0.), 2.3, alpha(0x96d4ff, a * 0.35), t * 1.6);
                }
                Spell::LIGHTNING_CLOAK => {
                    for i in 0..3 {
                        let q = t * 3.4 + i as f64 * 2.094;
                        let p = plus(w.at, q.cos() * 0.48, 1.35 + (t * 5. + i as f64 * 2.).sin() * 0.2, q.sin() * 0.48);
                        let n = 0.55 + 0.45 * (t * 17. + i as f64 * 3.).sin().abs();
                        show("lightning_orb", Stand::Face, p, 0.46, alpha(0xffffff, a * n), q * 2.);
                    }
                }
                Spell::FIRE_WALL => {
                    for k in -6_i32..=6 {
                        let p = along(w.at, w.dir, k as f64 * 0.48);
                        let y = self.floor_at(p[0], w.at[1], p[2]);
                        let wave = (t * 6.3 + k as f64 * 1.9).sin();
                        // it runs along the ground from the middle outwards
                        let up = ((t - k.abs() as f64 * 0.03) / 0.22).clamp(0., 1.);
                        let h = (1.25 + wave * 0.22 + (k & 1) as f64 * 0.3) * up;
                        held("fire_plume", Stand::Upright, [p[0], y + h * 0.46, p[2]], h, alpha(0xffffff, a * 0.95), wave * 0.8, looped("fire_plume", t, k as f64 * 0.37));
                    }
                }
                Spell::ICE_WALL => {
                    for k in -6_i32..=6 {
                        let p = along(w.at, w.dir, k as f64 * 0.48);
                        let y = self.floor_at(p[0], w.at[1], p[2]);
                        let up = ((t - k.abs() as f64 * 0.04) / 0.28).clamp(0., 1.);
                        let h = (1.75 + (k as f64 * 2.3).sin() * 0.6) * (1. - (1. - up) * (1. - up));
                        // the crystals shoot up, glint while they stand, and burst apart at the end
                        let end = (1. - (w.life - t) / 0.7).clamp(0., 1.);
                        let play = if end > 0. { 0.55 + end * 0.44 } else if t < 0.5 { t * 0.7 } else { 0.35 + 0.18 * ((t - 0.5) * 0.35 + k as f64 * 0.13).fract() };
                        held("ice_shatter", Stand::Upright, [p[0], y + h * 0.38, p[2]], h, alpha(0xffffff, (w.age / 0.18).min(1.)), (k as f64 * 1.7).sin() * 1.5, play);
                    }
                }
                Spell::FIRE_RUNE | Spell::FROST_RUNE | Spell::STORM_RUNE => {
                    let col = Magic::school(w.s).0;
                    let pulse = 0.72 + 0.18 * (t * 4.).sin();
                    show("arcane_circle", Stand::Flat, plus(w.at, 0., 0.11, 0.), 2.2, alpha(col, a * pulse), t * 0.5);
                    show("arcane_circle", Stand::Flat, plus(w.at, 0., 0.14, 0.), 1.2, alpha(col, a * pulse * 0.7), -t * 0.9);
                }
                Spell::ICE_STORM => {
                    show("wind_tornado", Stand::Upright, plus(w.at, 0., 1.75, 0.), 3.5, alpha(0xbfeaff, a * 0.9), (t * 5.).sin());
                    show("wind_tornado", Stand::Upright, plus(w.at, 0., 1.2, 0.), 2.4, alpha(0xeefaff, a * 0.6), (t * 5. + 3.14).sin());
                    show("wind_ring", Stand::Flat, plus(w.at, 0., 0.14, 0.), 4.6, alpha(0x96d4ff, a * 0.6), t * 4.);
                    for i in 0..6 {
                        let q = t * 5. + i as f64 * 1.047;
                        let r = 0.6 + (i % 3) as f64 * 0.45;
                        let p = plus(w.at, q.cos() * r, 0.4 + i as f64 * 0.42, q.sin() * r);
                        held("ice_shatter", Stand::Face, p, 0.34, alpha(0xeefaff, a), q, 0.4);
                    }
                }
                Spell::MEND => {
                    show("healing_spiral", Stand::Upright, plus(w.at, 0., 0.95 + (t * 0.8).fract() * 0.35, 0.), 2.2, alpha(0xffffff, a * 0.85), (t * 2.4).sin());
                    show("arcane_circle", Stand::Flat, plus(w.at, 0., 0.11, 0.), 2.1, alpha(0xffd478, a * 0.6), t * 0.8);
                }
                Spell::RADIANT_WARD => {
                    let f = w.dir;
                    let right = [f[2], 0., -f[0]];
                    let centre = plus(along(w.at, f, 0.95), 0., 1.15, 0.);
                    let pulse = 0.75 + 0.12 * (t * 5.).sin();
                    let name = s!("arcane_circle");
                    self.g.fx.card(&name, centre, right.map(|v| v * 0.62), [0., 0.9, 0.], alpha(0xffd478, a * pulse), 1.5, 0., 1., (t * 0.9).fract());
                    // two narrow wings bent back make it curve round the caster
                    for side in [-1., 1.] {
                        let p = along(along(centre, right, side * 0.78), f, -0.2);
                        let r = [right[0] * 0.2 - f[0] * side * 0.17, 0., right[2] * 0.2 - f[2] * side * 0.17];
                        self.g.fx.card(&name, p, r, [0., 0.7, 0.], alpha(0x8ff0e0, a * pulse * 0.6), 1.4, 0., 1., (t * 0.6).fract());
                    }
                    self.g.light(centre[0], centre[1], centre[2], 0.9 * a, 0.85 * a, 0.5 * a, 5.);
                }
                Spell::SOUL_TRAP => {
                    let m = arr3(&w.foe.mid());
                    let h = arr3(&w.by.hand(1, w.by.model.peek().scale.get() * w.by.scale()));
                    // the tether shows while the trap is fresh, then only the mark on its prey
                    let tie = (1. - (w.age - 1.2) / 0.8).clamp(0., 1.);
                    if tie > 0. {
                        let c = Card::new("lightning_arc white", Stand::Beam, h).to(m).size(0.3, 0.3).color(alpha(0x9048ff, a * tie)).turn(-t * 2., 0.).fade(0., 1.)
                            .glow(2.2);
                        Vfx::show(&self.g, &c);
                    }
                    show("void_burst", Stand::Face, plus(m, 0., w.foe.m.h() * 0.62, 0.), 0.55, alpha(0xffffff, a), t * 2.5);
                }
                Spell::VOID_RIFT => {
                    let open = (t / 0.4).min(1.) * ((w.life - t) / 0.5).clamp(0., 1.);
                    show("void_burst", Stand::Face, w.at, 3.4 * open, alpha(0xffffff, 0.95), t * 2.2);
                    show("void_burst", Stand::Face, w.at, 1.9 * open, alpha(0xc090ff, 0.85), -t * 3.5);
                    show("lightning_orb white", Stand::Face, w.at, 0.6 * open, alpha(0xe456d6, 0.8), t);
                    let g = self.floor_at(w.at[0], w.at[1] - 1.6, w.at[2]);
                    show("arcane_circle", Stand::Flat, [w.at[0], g + 0.11, w.at[2]], 4.6 * open, alpha(0x9048ff, 0.6), -t * 1.2);
                }
                Spell::TELEKINESIS => {
                    let h = arr3(&w.by.hand(1, w.by.model.peek().scale.get() * w.by.scale()));
                    let m = if w.foe.is_null() { plus(w.at, 0., 0.15, 0.) } else { arr3(&w.foe.mid()) };
                    let size = if w.foe.is_null() { 3.2 } else { w.foe.m.h() * 1.15 };
                    show("arcane_circle", if w.foe.is_null() { Stand::Flat } else { Stand::Face }, m, size, alpha(0x70f0dc, a * 0.75), t * 2.);
                    let c = Card::new("wind_ribbon", Stand::Beam, h).to(m).size(0.6, 0.6).color(alpha(0x90f0e8, a * 0.55)).turn(-t * 1.5, 0.).fade(0., 1.);
                    Vfx::show(&self.g, &c);
                }
                _ => {}
            }
        }
    }
    /// Where Detect Life shows somebody: the spot, the colour and how clearly.
    pub fn marks(&self) -> Vec<([f64; 3], i32, f64)> {
        let mut out = Vec::new();
        let me = self.g.player.peek().a.clone();
        for w in self.works.borrow().iter() {
            if w.s != Spell::DETECT_LIFE || w.by != me { continue; }
            let a = ((w.age - 0.3) / 0.3).clamp(0., 1.) * ((w.life - w.age) / 1.).clamp(0., 1.);
            for o in self.g.mobs.iter() {
                let o: Ref<Actor> = o.up_to::<Actor>().clone();
                if o.dead() || o.dist(&me) > 32. { continue; }
                out.push((arr3(&o.mid()), if self.g.hostile(&me, &o) { MAGENTA } else { EMERALD }, a));
            }
        }
        out
    }
    /// The release of a restyled or untargeted spell round the caster.
    pub fn aura(&self, by: &Ref<Actor>, s: Spell) {
        let feet = [by.m.x(), by.m.y(), by.m.z()];
        match s {
            Spell::MEND => {
                self.keep(self.begin(s, by, feet, [0., 0., 1.], 4.4, 1.));
                self.decal("arcane_circle", feet, 0.8, 2.6, alpha(0xffd478, 0.8), 0.8, 2.);
                self.vfx.lamp_on(by, 1.2, [2.4, 2., 1.], 8., 0.8);
            }
            Spell::PURIFY => {
                self.vfx.card(Card::new("healing_spiral", Stand::Upright, [0., 1., 0.]).on(by).size(1.4, 2.6).life(0.9).vel(0., 0.5, 0.).color(0xffc8ffe8_u32 as i32));
                self.decal("arcane_circle", feet, 1., 3., alpha(0x86eeaa, 0.85), 0.8, -2.);
                self.motes(plus(feet, 0., 1.4, 0.), 10, 0.5, 1.2, SILVER, 4.);
                self.vfx.lamp_on(by, 1.2, [1.2, 2.6, 1.6], 7., 0.6);
            }
            Spell::STONESKIN => {
                self.decal("arcane_circle", feet, 3., 1.5, alpha(0xd8c4a0, 0.85), 0.9, 1.5);
                self.decal("wind_ring", feet, 0.6, 3.2, alpha(0xc8b89a, 0.8), 0.45, 0.);
                self.vfx.lamp_on(by, 1., [1.6, 1.3, 0.9], 6., 0.5);
            }
            Spell::STILLNESS => {
                self.decal("arcane_circle", feet, 2., 22., alpha(0xffe8b0, 0.75), 1.6, 0.25);
                self.decal("wind_ring", feet, 1., 30., alpha(0xfff0c0, 0.55), 1.2, 0.);
                self.face("arcane_circle", plus(feet, 0., 1.4, 0.), 0.4, 3.4, alpha(0xffe8b0, 0.7), 0.7);
                self.vfx.lamp_on(by, 1.4, [2.6, 2.3, 1.4], 14., 1.2);
            }
            Spell::GALE => {
                self.vfx.card(Card::new("wind_tornado", Stand::Upright, plus(feet, 0., 1.6, 0.)).size(1.8, 4.2).color(alpha(0xe6f6ee, 0.85)).life(0.7));
                self.decal("wind_ring", feet, 1., 9., alpha(0xe6f6ee, 0.85), 0.5, 0.);
                for i in 0..4 {
                    let a = i as f64 * 1.571 + 0.5;
                    self.vfx.card(Card::new("wind_ribbon", Stand::Beam, plus(feet, a.sin(), 0.6, a.cos())).to(plus(feet, a.sin() * 2., 2.4, a.cos() * 2.))
                        .size(1.4, 1.4).color(alpha(0xc8ffe8, 0.5)).vel(a.sin() * 2., 4., a.cos() * 2.).life(0.6).after(0.05));
                }
            }
            _ => {}
        }
    }
    /// Now and then a ribbon of wind crosses open country.
    pub fn breeze(&self, dt: f64) {
        self.gust.sub(dt);
        if self.gust.get() > 0. { return; }
        self.gust.set(2.5 + self.g.rnd.next_double() * 4.);
        let a = self.g.player.peek().a.clone();
        let (wx, wz) = (self.g.fx.wind_x.get(), self.g.fx.wind_z.get());
        let speed = hypot(wx, wz);
        if speed < 0.25 || a.dead() { return; }
        let yaw = self.g.player.peek().yaw.get();
        let turn = self.g.rnd.next_gaussian() * 0.7;
        let far = 9. + self.g.rnd.next_double() * 14.;
        let (x, z) = (a.m.x() + (yaw + turn).sin() * far, a.m.z() - (yaw + turn).cos() * far);
        let ground = self.g.world.peek().floor(x, a.m.y() + 14., z);
        let y = ground.max(a.m.y() - 4.) + 1.2 + self.g.rnd.next_double() * 2.4;
        // only under the open sky: not indoors, not in a cave, not in a thick wood
        if ground < 0. || self.g.world.peek().light(x, y, z)[0] < 0.92 || self.g.world.peek().light(a.m.x(), a.m.y() + 1.6, a.m.z())[0] < 0.92 { return; }
        let (dx, dz) = (wx / speed, wz / speed);
        let h = 0.55 + self.g.rnd.next_double() * 0.45;
        let len = h * crate::hp::vfx::aspect("wind_ribbon") * 1.6;
        let strong = (speed / 3.).clamp(0.5, 1.);
        self.vfx.card(Card::new("wind_ribbon", Stand::Beam, [x, y, z]).to([x + dx * len, y, z + dz * len]).size(h * 1.6, h * 1.6)
            .color(alpha(0xeef6f4, 0.30 * strong)).glow(0.9).vel(dx * (2.5 + speed), 0.1, dz * (2.5 + speed)).life(2.8).fade(0.8, 0.45));
    }
    /// The painted flame over a torch, a lantern or a bowl of fire, h high. d is how far the eye is, squared.
    pub fn flame(&self, x: f64, y: f64, z: f64, h: f64, d: f64) {
        if d > 40. * 40. { return; }
        let t = self.g.clock.get();
        // each one flickers to its own beat
        let beat = x * 3.7 + y * 2.3 + z * 1.9;
        let lick = (t * 11. + beat).sin() * 0.07 + (t * 17.3 + beat * 2.).sin() * 0.05;
        // a little towards the eye, so that the model under it does not cut it
        let (ex, ez) = (self.g.cam.x.get() - x, self.g.cam.z.get() - z);
        let l = hypot(ex, ez).max(0.1);
        let p = [x + ex / l * 0.05, y, z + ez / l * 0.05];
        let sway = (t * 4.3 + beat).sin() * 0.55 + self.g.fx.wind_x.get() * 0.12;
        let tall = h * (1. + lick);
        Vfx::show(&self.g, &Card::new("fire_plume", Stand::Upright, [p[0], p[1] + tall * 0.4, p[2]]).size(tall, tall).turn(sway, 0.).color(0xe6ffffff_u32 as i32)
            .fade(0., 1.).glow(1.5).play(looped("fire_plume", t, beat * 0.159)));
        let core = h * (0.55 - lick);
        Vfx::show(&self.g, &Card::new("fire_plume", Stand::Upright, [p[0], p[1] + core * 0.38, p[2]]).size(core, core).turn(-sway, 0.).color(0xc0ffe6b0_u32 as i32)
            .fade(0., 1.).glow(2.2).play(looped("fire_plume", t * 1.3, beat * 0.159 + 0.5)));
        if d < 14. * 14. {
            if self.g.rnd.next_double() < self.g.frame.get() * 1.4 {
                self.g.fx.add(Fx::SPARK, x, y + h * 0.7, z, self.g.rnd.next_gaussian() * 0.12 + self.g.fx.wind_x.get() * 0.05, 0.55,
                    self.g.rnd.next_gaussian() * 0.12 + self.g.fx.wind_z.get() * 0.05, 0.03, 1.1, 0xffffa040_u32 as i32, 5., -0.5, 0.6);
            }
            if d < 9. * 9. {
                let n = 0.34 + lick;
                self.g.light(x, y + h * 0.5, z, 1.5 * n, 0.85 * n, 0.3 * n, 5.);
            }
        }
    }
    /// The ring thrown up where somebody comes down hard.
    pub fn landing(&self, a: &Ref<Actor>, speed: f64) {
        if speed < 9.5 { return; }
        let p = [a.m.x(), a.m.y(), a.m.z()];
        let k = ((speed - 9.5) / 10.).min(1.);
        self.decal("wind_ring", p, 0.8, 3. + k * 3., alpha(0xe8e0d0, 0.6 + k * 0.3), 0.45, 0.);
        Vfx::sound(&self.g, p, &[("spell_wind", 0.25 + k * 0.35, 1.9, 0.), ("thud", 0.4 + k * 0.5, 0.75, 0.)]);
    }
    /// The trail of a heavy or enchanted swing: flame for a burning weapon, wind for the rest.
    pub fn swoosh(&self, a: &Ref<Actor>, fire: bool) {
        let yaw = a.yaw();
        let off = [yaw.sin() * 1.05, 1.15, yaw.cos() * 1.05];
        let turn = -0.5 + self.g.rnd.next_double() * 0.5;
        let c = Card::new(if fire { "fire_slash" } else { "wind_slash" }, Stand::Face, off).on(a).size(1., 1.75).turn(turn, -2.2).life(0.34).after(0.12)
            .color(if fire { -1 } else { alpha(0xe6f6ee, 0.7) }).glow(if fire { 1.6 } else { 1.2 });
        self.vfx.card(c);
        if fire {
            self.vfx.lamp_on(a, 1.2, [2.4, 1.2, 0.4], 5., 0.35);
            Vfx::sound(&self.g, [a.m.x(), a.m.y() + 1.2, a.m.z()], &[("fire", 0.5, 1.3, 0.1)]);
        }
    }
}
