#[allow(unused_imports)]
use crate::prelude::*;
use crate::hp::vfx::{Card, Stand, Vfx};
use std::cell::RefCell;

/// Spells in flight and at work. Anyone may cast them: the player, sorcerers in dungeons, enchanted weapons.
#[derive(Default)]
#[repr(C)]
pub struct Magic {
    pub g: Fin<Ref<Game>>,
    pub flying: Fin<List<Ref<Fly>>>,
    pub stars: Fin<List<Ref<Star>>>,
    /// Time left of the light, the healing, the stone skin and the stillness.
    pub wisp: Var<f64>,
    pub mend: Var<f64>,
    pub skin: Var<f64>,
    pub still: Var<f64>,
    pub mend_rate: Var<f64>,
    pub wx: Var<f64>,
    pub wy: Var<f64>,
    pub wz: Var<f64>,
    pub flakes: Fin<List<Arr<f64>>>,
    /// The pictures and lights of spells (vfx.rs) and the spells that last (grimoire.rs).
    pub vfx: Vfx,
    pub works: RefCell<Vec<crate::hp::grimoire::Work>>,
    /// Time left of the radiant ward.
    pub ward: Var<f64>,
    /// Seconds until the next ribbon of wind.
    pub gust: Var<f64>,
}
impl rt::Obj for Magic {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 295, name: "hp.Magic", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.flying, to);
        rt::cycles::see(&self.stars, to);
        rt::cycles::see(&self.flakes, to);
    }
}
#[allow(dead_code)]
impl Magic {
    pub fn new(g: &Ref<Game>) -> Ref<Magic> {
        let it = Ref::<Magic>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.flying, List::new());
        Fin::init(&self.stars, List::new());
        Fin::init(&self.flakes, List::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.flakes.clear();
        self.flying.clear();
        self.stars.clear();
        self.vfx.clear();
        self.works.borrow_mut().clear();
        self.ward.set(0.);
        self.wisp.set(self.mend.put(self.skin.put(self.still.put(0.))));
    }
    /// Casts a spell from the caster's hand towards a point. power 1 is a plain cast.
    pub fn cast(&self, s: Spell, by: &Ref<Actor>, at: &Arr<f64>, power: f64) -> bool {
        let h: Arr<f64> = by.hand(1, by.model.peek().scale.get() * by.scale());
        let mut ox: f64 = h[0];
        let mut oy: f64 = h[1] + 0.1;
        let mut oz: f64 = h[2];
        if self.g.world.peek().solid_at(ox, oy, oz) {
            ox = by.m.x();
            oy = by.m.y() + by.m.h() * 0.8;
            oz = by.m.z();
        }
        let mut dx: f64 = at[0] - ox;
        let mut dy: f64 = at[1] - oy;
        let mut dz: f64 = at[2] - oz;
        let l: f64 = max(0.01, (dx * dx + dy * dy + dz * dz).sqrt());
        dx /= l;
        dy /= l;
        dz /= l;
        let c: i32 = 0xff000000_u32 as i32 | s.color.get();
        let o = [ox, oy, oz];
        match s {
            Spell::ICE_LANCE => {
                self.shoot(s, by, ox, oy, oz, dx * 32., dy * 32., dz * 32., 2., 1.35 * power, 0.19);
                self.face("ice_shatter", o, 0.3, 0.9, -1, 0.2);
                Vfx::sound(&self.g, o, &[("spell_frost", 0.7, 1.35, 0.), ("clink", 0.5, 1.5, 0.), ("glitter", 0.35, 1.2, 0.08)]);
            }
            Spell::PURIFY => {
                by.set_poison(by.set_bleeding(by.set_burning(by.set_webbed(0.))));
                self.aura(by, s);
                Vfx::sound(&self.g, o, &[("spell_soft", 0.8, 1.3, 0.), ("glitter", 0.5, 1.4, 0.05), ("bell", 0.25, 1.9, 0.2)]);
            }
            Spell::TEMPEST => {
                let mut struck: i32 = 0;
                for foe in self.all().iter() {
                    if !foe.dead() && self.g.hostile(by, &foe) && by.dist(&foe) < 8. {
                        if struck < 4 { self.sky_strike([foe.m.x(), foe.m.y() + 0.1, foe.m.z()], 0.8); } else {
                            self.bolt(foe.m.x(), foe.m.y() + 7., foe.m.z(), foe.m.x(), foe.m.y() + 0.5, foe.m.z(), c);
                        }
                        struck += 1;
                        self.shock(&foe);
                        self.harm(by, &foe, 9. * power, 0., 0., 0., 0., 0, false);
                    }
                }
                self.tempest(by, power);
                Vfx::sound(&self.g, o, &[("spell_thunder", 0.9, 0.8, 0.), ("spell_wind", 0.8, 0.6, 0.05), ("spell_thunder", 0.4, 0.55, 1.1)]);
            }
            Spell::BOLT => {
                self.shoot(s, by, ox, oy, oz, dx * 36., dy * 36., dz * 36., 1.6, power, 0.16).aim.set(self.target(by, ox, oy, oz, dx, dy, dz, 34.));
                self.face("lightning_orb", o, 0.9, 0.3, -1, 0.14);
                Vfx::sound(&self.g, o, &[("spell_bolt", 0.7, 1., 0.), ("hiss", 0.25, 1.7, 0.02)]);
            }
            Spell::FIREBALL => {
                self.shoot(s, by, ox, oy, oz, dx * 24., dy * 24. + 0.8, dz * 24., 3., power, 0.34);
                self.face("fire_burst", o, 0.4, 1.3, -1, 0.18);
                self.vfx.lamp(o, [4., 2.2, 0.7], 10., 0.2);
                Vfx::sound(&self.g, o, &[("spell_fire", 0.8, 1., 0.), ("spell_wind", 0.5, 0.8, 0.), ("fire", 0.5, 0.75, 0.1)]);
            }
            Spell::WISP => {
                self.wisp.set(120.);
                self.wx.set(ox);
                self.wy.set(oy);
                self.wz.set(oz);
                self.decal("arcane_circle", [by.m.x(), by.m.y(), by.m.z()], 2.2, 1.2, 0xff9048ff_u32 as i32, 0.7, 3.);
                self.face("void_burst", o, 2.2, 0.2, -1, 0.45);
                self.vfx.lamp(o, [2.4, 1.4, 3.], 8., 0.5);
                Vfx::sound(&self.g, o, &[("spell_soft", 0.7, 1.2, 0.), ("spell_blink", 0.3, 1.6, 0.), ("glitter", 0.4, 1.3, 0.2)]);
            }
            Spell::MEND => {
                self.mend.set(4.);
                self.mend_rate.set(2. * power);
                self.aura(by, s);
                Vfx::sound(&self.g, o, &[("spell_soft", 0.8, 0.9, 0.), ("glitter", 0.4, 1., 0.15), ("spell_soft", 0.5, 1.2, 0.45)]);
            }
            Spell::STONESKIN => {
                self.skin.set(14. * (0.8 + 0.2 * power));
                self.g.fx.burst(Fx::CHUNK, 22, by.m.x(), by.m.y() + 1., by.m.z(), 0.5, 1.6, 0.07, 0.8, c, 0., 4.);
                self.aura(by, s);
                Vfx::sound(&self.g, o, &[("spell_earth", 0.9, 1., 0.), ("crumble", 0.4, 1.2, 0.06)]);
            }
            Spell::FROSTRING => {
                let feet = [by.m.x(), by.m.y(), by.m.z()];
                self.snow(by.m.x(), by.m.y(), by.m.z(), 6., 36);
                self.decal("wind_ring", feet, 1., 14., 0xe096d4ff_u32 as i32, 0.6, 1.);
                self.decal("arcane_circle", feet, 1.5, 7., 0xb4eefaff_u32 as i32, 0.9, -1.);
                for i in 0..10 {
                    let a: f64 = i as f64 * 0.6283;
                    let r: f64 = if i % 2 == 0 { 3. } else { 5. };
                    let p = [feet[0] + a.sin() * r, feet[1] + 0.7, feet[2] + a.cos() * r];
                    self.vfx.card(Card::new("ice_shatter", Stand::Face, p).size(0.4, 1.9).turn(a, 0.5).life(0.6).after(0.03 * r));
                }
                self.vfx.lamp([feet[0], feet[1] + 1., feet[2]], [1.4, 2.8, 4.5], 16., 0.5);
                self.around(by, by.m.x(), by.m.y() + 0.8, by.m.z(), 6.2, 6. * power, 5., s);
                Vfx::sound(&self.g, o, &[("spell_wind", 0.8, 1.3, 0.), ("spell_frost", 0.9, 1., 0.03), ("break_glass", 0.6, 0.85, 0.1), ("glitter", 0.5, 0.7, 0.25)]);
            }
            Spell::GALE => {
                by.m.set_vy(19.);
                by.m.set_ground(false);
                self.aura(by, s);
                self.g.fx.burst(Fx::PUFF, 18, by.m.x(), by.m.y() + 0.2, by.m.z(), 0.8, 4., 0.5, 0.7, 0x90e8fff4_u32 as i32, 0., -1.);
                self.around(by, by.m.x(), by.m.y() + 0.6, by.m.z(), 5., 2. * power, 11., s);
                Vfx::sound(&self.g, o, &[("spell_wind", 1., 1., 0.), ("bigswing", 0.5, 0.6, 0.), ("spell_wind", 0.4, 1.5, 0.25)]);
            }
            Spell::CHAIN => {
                let t: Ref<Actor> = self.target(by, ox, oy, oz, dx, dy, dz, 26.);
                if t.is_null() {
                    self.bolt(ox, oy, oz, ox + dx * 14., oy + dy * 14., oz + dz * 14., c);
                    Vfx::sound(&self.g, o, &[("spell_bolt", 0.7, 0.9, 0.), ("spell_thunder", 0.5, 1.4, 0.03)]);
                    return true;
                }
                self.chain(by, &t, &arr![ox, oy, oz], 5, 11. * power, &Set::new());
            }
            Spell::BLINK => {
                let mut best: f64 = 0.;
                {
                    let mut q: f64 = 1.;
                    while q <= 15. {
                        let x: f64 = by.m.x() + dx * q;
                        let y: f64 = by.m.y() + dy * q;
                        let z: f64 = by.m.z() + dz * q;
                        if y < 2. || !self.g.world.peek().ready(x, z) { break; }
                        if by.m.free_3(x, y, z) { best = q; } else if by.m.free_3(x, y + 1.05, z) { best = q; } else if q > best + 1.5 { break; }
                        q += 0.5;
                    }
                }
                if best < 1.5 { return false; }
                let from = [by.m.x(), by.m.y(), by.m.z()];
                self.decal("arcane_circle", from, 2.6, 0.4, 0xffb060ff_u32 as i32, 0.4, 6.);
                self.face("void_burst", [from[0], from[1] + 1., from[2]], 2.4, 0.3, -1, 0.35);
                let mut y: f64 = by.m.y() + dy * best;
                if !by.m.free_3(by.m.x() + dx * best, y, by.m.z() + dz * best) { y += 1.05; }
                by.m.set_x(by.m.x() + dx * best);
                by.m.set_y(y);
                by.m.set_z(by.m.z() + dz * best);
                by.m.set_vy(0.);
                by.m.set_fell(0.);
                let to = [by.m.x(), by.m.y(), by.m.z()];
                self.face("void_burst", [to[0], to[1] + 1., to[2]], 0.4, 2.6, -1, 0.4);
                self.decal("wind_ring", to, 0.5, 3.6, 0xd0e08aff_u32 as i32, 0.4, 0.);
                self.vfx.lamp([to[0], to[1] + 1., to[2]], [2.6, 1., 4.], 9., 0.35);
                Vfx::sound(&self.g, to, &[("spell_blink", 0.9, 1., 0.), ("glitter", 0.35, 1.6, 0.), ("spell_wind", 0.3, 1.9, 0.05)]);
            }
            Spell::STARFALL => {
                let t: Arr<f64> = self.ground(at, ox, oy, oz, dx, dy, dz);
                for i in 0..9 {
                    let q: Ref<Star> = Star::new();
                    let a: f64 = self.g.rnd.next_double() * 6.283;
                    let r: f64 = if i == 0 { 0. } else { 1.5 + self.g.rnd.next_double() * 5.5 };
                    q.x.set(t[0] + a.sin() * r);
                    q.z.set(t[2] + a.cos() * r);
                    let f: f64 = self.g.world.peek().floor(q.x.get(), t[1] + 6., q.z.get());
                    q.y.set(if f < 0. { t[1] } else { f });
                    q.wait.set(0.7 + i as f64 * 0.24);
                    q.power.set(power);
                    q.by.set(by.clone());
                    self.stars.add(q.clone());
                }
                self.decal("arcane_circle", [t[0], t[1], t[2]], 2., 13., 0xc0ff8a28_u32 as i32, 2.6, 0.6);
                Vfx::sound(&self.g, o, &[("spell_soft", 1., 0.6, 0.), ("spell_wind", 0.7, 0.55, 0.15), ("spell_wind", 0.6, 1.6, 0.35)]);
            }
            Spell::STILLNESS => {
                self.still.set(6.);
                self.aura(by, s);
                Vfx::sound(&self.g, o, &[("slowtime", 1., 0.8, 0.), ("bell", 0.5, 0.6, 0.)]);
            }
            _ => return self.invoke(s, by, o, [dx, dy, dz], at, power),
        }
        true
    }
    /// A blade of wind thrown by a heavy blow.
    pub fn wind(&self, by: &Ref<Actor>, damage: f64) {
        let a: f64 = by.yaw();
        let f: Ref<Fly> = self.shoot(Spell::GALE, by, by.m.x() + a.sin() * 0.8, by.m.y() + by.m.h() * 0.6, by.m.z() + a.cos() * 0.8, a.sin() * 21., 0.,
            a.cos() * 21., 0.75, damage, 0.6);
        f.wind.set(true);
        self.sound(&s!("bigswing"), f.x.get(), f.y.get(), f.z.get(), 0.7, 1.4);
    }
    pub fn shoot(&self, s: Spell, by: &Ref<Actor>, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, life: f64, power: f64, size: f64) -> Ref<Fly> {
        let f: Ref<Fly> = Fly::new();
        f.s.set(s);
        f.by.set(by.clone());
        f.x.set(x);
        f.y.set(y);
        f.z.set(z);
        f.vx.set(vx);
        f.vy.set(vy);
        f.vz.set(vz);
        f.life.set(life);
        f.power.set(power);
        f.size.set(size);
        self.flying.add(f.clone());
        f
    }
    pub fn sound(&self, n: &Str, x: f64, y: f64, z: f64, v: f64, p: f64) { self.g.sound.at(n, x, y, z, v, p * (0.95 + self.g.rnd.next_double() * 0.1)); }
    pub fn ring(&self, by: &Ref<Actor>, c: i32, r: f64) {
        self.g.fx.floor(&s!("Magic Circle"), by.m.x(), by.m.y() + 0.06, by.m.z(), r * 0.7, by.yaw(), 0.9, c, 3.);
        self.g.fx.add(Fx::RING, by.m.x(), by.m.y() + 0.12, by.m.z(), 0., 0., 0., r * 0.8, 0.55, c, 3., 0., 0.);
        self.g.fx.add(Fx::RING, by.m.x(), by.m.y() + 0.2, by.m.z(), 0., 0.4, 0., r * 0.55, 0.75, c, 3., 0., 0.);
    }
    pub fn ground(&self, at: &Arr<f64>, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64) -> Arr<f64> {
        let l: f64 = min(34., (Actor::sq(at[0] - ox) + Actor::sq(at[1] - oy) + Actor::sq(at[2] - oz)).sqrt());
        let x: f64 = ox + dx * l;
        let y: f64 = oy + dy * l;
        let z: f64 = oz + dz * l;
        let f: f64 = self.g.world.peek().floor(x, y + 0.5, z);
        arr![x, if f < 0. { y } else { f }, z]
    }
    /// The enemy closest to a line of sight.
    pub fn target(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, far: f64) -> Ref<Actor> {
        let mut best: Ref<Actor> = Ref::NULL;
        let mut b: f64 = 0.16;
        for o in self.all().iter() {
            if o.dead() || !self.g.hostile(by, &o) { continue; }
            let ex: f64 = o.m.x() - x;
            let ey: f64 = o.m.y() + o.m.h() * 0.55 - y;
            let ez: f64 = o.m.z() - z;
            let d: f64 = (ex * ex + ey * ey + ez * ez).sqrt();
            if d > far { continue; }
            let off: f64 = 1. - (ex * dx + ey * dy + ez * dz) / d;
            let s: f64 = off * (0.6 + d / far);
            if s < b && self.g.space.peek().ray(x, y, z, ex / d, ey / d, ez / d, d - o.m.w(), false).is_null() {
                b = s;
                best = o.clone();
            }
        }
        best
    }
    pub fn all(&self) -> List<Ref<Actor>> {
        let l: List<Ref<Actor>> = List::copy_all(self.g.mobs.up_to::<Actor>());
        l.add(self.g.player.peek().a.clone());
        l
    }
    pub fn harm(&self, by: &Ref<Actor>, o: &Ref<Actor>, damage: f64, dx: f64, dz: f64, push: f64, lift: f64, gem: i32, heavy: bool) {
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(by.clone());
        b.damage.set(damage);
        b.dx.set(dx);
        b.dz.set(dz);
        b.dy.set(0.2);
        b.push.set(push);
        b.lift.set(lift);
        b.gem.set(gem);
        b.heavy.set(heavy);
        b.magic.set(true);
        b.sever.set(if heavy { 0.8 } else { 0.2 });
        o.take(&b);
        if *by == self.g.player.peek().a {
            self.g.hud.target.set(o.clone());
            self.g.hud.target_t.set(5.);
            self.g.hud.hit(false);
        }
    }
    /// Hurts every enemy around a point.
    pub fn around(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, r: f64, damage: f64, push: f64, s: Spell) {
        for o in self.all().iter() {
            if o.dead() || !self.g.hostile(by, &o) { continue; }
            let dx: f64 = o.m.x() - x;
            let dy: f64 = o.m.y() + o.m.h() * 0.5 - y;
            let dz: f64 = o.m.z() - z;
            let d: f64 = (dx * dx + dy * dy + dz * dz).sqrt() - o.m.w();
            if d > r { continue; }
            let k: f64 = 1. - 0.6 * max(0., d) / r;
            let h: f64 = hypot(dx, dz) + 1e-6;
            self.harm(by, &o, damage * k, dx / h, dz / h, push * k, push * 0.35 * k, if s == Spell::FIREBALL || s == Spell::STARFALL { 2 } else { 0 },
                s == Spell::STARFALL || s == Spell::FIREBALL);
            if s == Spell::FROSTRING {
                o.set_frozen(max(o.frozen(), 6.));
                o.set_stun(max(o.stun(), 1.6));
            }
        }
    }
    /// Lightning that leaps on to more enemies.
    pub fn chain(&self, by: &Ref<Actor>, first: &Ref<Actor>, from: &Arr<f64>, jumps: i32, damage: f64, hit: &Set<Ref<Actor>>) {
        let mut t: Ref<Actor> = first.clone();
        let mut p: Arr<f64> = from.clone();
        {
            let mut i: i32 = 0;
            while i < jumps && !t.is_null() {
                hit.add(t.clone());
                let q: Arr<f64> = arr![t.m.x(), t.m.y() + t.m.h() * 0.55, t.m.z()];
                self.bolt(p[0], p[1], p[2], q[0], q[1], q[2], 0xffb8a0ff_u32 as i32);
                let h: f64 = hypot(q[0] - p[0], q[2] - p[2]) + 1e-6;
                self.harm(by, &t, damage * (0.82_f64).powf(i as f64), (q[0] - p[0]) / h, (q[2] - p[2]) / h, 1.5, 0.5, 0, false);
                self.shock(&t);
                self.g.fx.burst(Fx::SPARK, 10, q[0], q[1], q[2], 0.2, 4., 0.05, 0.3, 0xffd8c8ff_u32 as i32, 6., 2.);
                self.face("lightning_orb", [q[0], q[1], q[2]], 1.2, 0.35, -1, 0.3);
                p = q.clone();
                let mut n: Ref<Actor> = Ref::NULL;
                let mut b: f64 = 8.;
                for o in self.all().iter() {
                    if !o.dead() && !hit.contains(&o) && self.g.hostile(by, &o) {
                        let d: f64 = o.dist(&t);
                        if d < b {
                            b = d;
                            n = o.clone();
                        }
                    }
                }
                t = n.clone();
                i += 1;
            }
        }
        self.sound(&s!("spell_thunder"), from[0], from[1], from[2], 0.9, 1.);
    }
    /// Lightning out of the sky.
    pub fn strike(&self, x: f64, y: f64, z: f64) { self.sky_strike([x, y, z], 0.8); }
    pub fn bolt(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, col: i32) {
        self.arc([x0, y0, z0], [x1, y1, z1], 0.55, col, 0.22, 0.);
        self.vfx.lamp([x1, y1, z1], [1.8, 1.9, 3.6], 9., 0.2);
    }
    pub fn update(&self, dt: f64) {
        let p: Ref<Actor> = self.g.player.peek().a.clone();
        self.vfx.update(dt);
        self.works_update(dt);
        self.breeze(dt);
        if self.ward.get() > 0. { self.ward.sub(dt); }
        if self.mend.get() > 0. {
            self.mend.sub(dt);
            p.set_hp(min(p.max(), p.hp() + self.mend_rate.get() * dt));
            if self.g.rnd.next_double() < dt * 26. {
                self.g.fx.add(self.g.fx.or(&s!("Heal"), Fx::STAR), p.m.x() + self.g.rnd.next_gaussian() * 0.35, p.m.y() + self.g.rnd.next_double() * 1.4,
                    p.m.z() + self.g.rnd.next_gaussian() * 0.35, 0., 1.2, 0., 0.12, 0.8, 0xff8af89a_u32 as i32, 4., -0.5, 1.);
            }
        }
        if self.skin.get() > 0. {
            self.skin.sub(dt);
            if self.g.rnd.next_double() < dt * 5. {
                self.g.fx.add(Fx::CHUNK, p.m.x() + self.g.rnd.next_gaussian() * 0.35, p.m.y() + 1.2, p.m.z() + self.g.rnd.next_gaussian() * 0.35, 0., 0.3, 0.,
                    0.05, 0.6, 0xffc8b89a_u32 as i32, 0., 5., 0.5);
            }
        }
        if self.still.get() > 0. { self.still.sub(dt); }
        if self.wisp.get() > 0. {
            self.wisp.sub(dt);
            let t: f64 = self.g.clock.get() * 1.4;
            let tx: f64 = p.m.x() + t.sin() * 0.5 - p.yaw().sin() * 0.4 + p.yaw().cos() * 0.6;
            let ty: f64 = p.m.y() + 2.05 + (t * 1.7).sin() * 0.12;
            let tz: f64 = p.m.z() + t.cos() * 0.5 - p.yaw().cos() * 0.4 - p.yaw().sin() * 0.6;
            let k: f64 = 1. - (-dt * 4.).exp();
            self.wx.add((tx - self.wx.get()) * k);
            self.wy.add((ty - self.wy.get()) * k);
            self.wz.add((tz - self.wz.get()) * k);
            if self.g.rnd.next_double() < dt * 14. {
                self.g.fx.add(Fx::STAR, self.wx.get(), self.wy.get(), self.wz.get(), self.g.rnd.next_gaussian() * 0.2, -0.2, self.g.rnd.next_gaussian() * 0.2,
                    0.08, 0.8, 0xffffe08a_u32 as i32, 4., 0.3, 1.);
            }
            self.g.light(self.wx.get(), self.wy.get(), self.wz.get(), 3.4, 2.5, 1.2, 17.);
        }
        for i in (0..=self.flying.size() - 1).rev() {
            let f: Ref<Fly> = self.flying.get(i);
            f.life.sub(dt);
            if f.life.get() <= 0. {
                if f.s.get() == Spell::FIREBALL { self.burst(&f); }
                self.flying.remove_at(i);
                continue;
            }
            if !f.aim.peek().is_null() && !f.aim.peek().dead() {
                let sp: f64 = (f.vx.get() * f.vx.get() + f.vy.get() * f.vy.get() + f.vz.get() * f.vz.get()).sqrt();
                let ex: f64 = f.aim.peek().m.x() - f.x.get();
                let ey: f64 = f.aim.peek().m.y() + f.aim.peek().m.h() * 0.55 - f.y.get();
                let ez: f64 = f.aim.peek().m.z() - f.z.get();
                let l: f64 = (ex * ex + ey * ey + ez * ez).sqrt() + 1e-6;
                let k: f64 = min(1., dt * 6.);
                f.vx.add((ex / l * sp - f.vx.get()) * k);
                f.vy.add((ey / l * sp - f.vy.get()) * k);
                f.vz.add((ez / l * sp - f.vz.get()) * k);
            }
            if f.s.get() == Spell::FIREBALL { f.vy.sub(4. * dt); }
            self.step(&f, dt, i);
        }
        for i in (0..=self.stars.size() - 1).rev() {
            let s: Ref<Star> = self.stars.get(i);
            s.wait.sub(dt);
            let h: f64 = max(0., s.wait.get()) * 60.;
            if s.wait.get() < 0.7 {
                let x: f64 = s.x.get() + h * 0.35;
                let y: f64 = s.y.get() + h;
                let z: f64 = s.z.get() + h * 0.2;
                for k in 0..3 {
                    self.g.fx.add(Fx::SPARK, x + self.g.rnd.next_gaussian() * 0.3, y + self.g.rnd.next_double() * 2., z + self.g.rnd.next_gaussian() * 0.3, 0.,
                        2., 0., 0.3, 0.5, 0xffff9a40_u32 as i32, 5., 0., 1.);
                }
                self.g.light(x, y + 0.5, z, 4., 2.4, 0.9, 18.);
            }
            if s.wait.get() <= 0. {
                self.stars.remove_at(i);
                self.g.fx.burst(Fx::SPARK, 40, s.x.get(), s.y.get() + 0.4, s.z.get(), 0.4, 8., 0.12, 0.7, 0xffffb050_u32 as i32, 6., 9.);
                self.g.fx.burst(Fx::PUFF, 12, s.x.get(), s.y.get() + 0.4, s.z.get(), 0.8, 3., 0.9, 1., 0xa0604838_u32 as i32, 0., -0.6);
                self.bloom([s.x.get(), s.y.get() + 0.5, s.z.get()], 3.2);
                self.around(&s.by.get(), s.x.get(), s.y.get() + 0.5, s.z.get(), 3.4, 15. * s.power.get(), 7., Spell::STARFALL);
                self.g.shake(0.35 * max(0., 1. - hypot(s.x.get() - p.m.x(), s.z.get() - p.m.z()) / 40.));
            }
        }
    }
    pub fn step(&self, f: &Ref<Fly>, dt: f64, i: i32) {
        let nx: f64 = f.x.get() + f.vx.get() * dt;
        let ny: f64 = f.y.get() + f.vy.get() * dt;
        let nz: f64 = f.z.get() + f.vz.get() * dt;
        let len: f64 = (f.vx.get() * f.vx.get() + f.vy.get() * f.vy.get() + f.vz.get() * f.vz.get()).sqrt() * dt;
        let r: Ref<space::Ray> = self.g.space.peek().ray(f.x.get(), f.y.get(), f.z.get(), f.vx.get() * dt / len, f.vy.get() * dt / len, f.vz.get() * dt / len,
            len, false);
        let mut who: Ref<Actor> = Ref::NULL;
        for o in self.all().iter() {
            if o == f.by.get() || o.dead() || f.cut.contains(&o) || !self.g.hostile(f.by.peek(), &o) { continue; }
            let ey: f64 = max(o.m.y(), min(o.m.y() + o.m.h(), ny));
            let d: f64 = (Actor::sq(o.m.x() - nx) + Actor::sq(ey - ny) + Actor::sq(o.m.z() - nz)).sqrt();
            if d < o.m.w() + f.size.get() + 0.12 {
                if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. {
                    self.g.dodged(&o, f.by.peek());
                    continue;
                }
                who = o.clone();
                break;
            }
        }
        if f.wind.get() && !who.is_null() {
            f.cut.add(who.clone());
            let h: f64 = hypot(f.vx.get(), f.vz.get()) + 1e-6;
            self.harm(&f.by.get(), &who, f.power.get(), f.vx.get() / h, f.vz.get() / h, 5., 2., 0, true);
            self.sound(&s!("slice"), who.m.x(), who.m.y() + 1., who.m.z(), 0.7, 1.4);
            who = Ref::NULL;
        }
        // the wind cuts through everyone in its way
        if !who.is_null() || !r.is_null() {
            if !who.is_null() {
                f.x.set(nx);
                f.y.set(ny);
                f.z.set(nz);
            } else {
                f.x.set(r.px.get());
                f.y.set(r.py.get());
                f.z.set(r.pz.get());
            }
            let kind: Spell = f.s.get();
            if kind == Spell::FIREBALL { self.burst(f); } else {
                if kind == Spell::ICE_LANCE {
                    self.snow(f.x.get(), f.y.get(), f.z.get(), 0.8, 9);
                    if !who.is_null() { who.set_frozen(max(who.frozen(), 3.)); }
                }
                if kind == Spell::BOLT && !who.is_null() { self.shock(&who); }
                if kind == Spell::FIREBOLT && !who.is_null() { who.set_burning(max(who.burning(), 2.)); }
                if !who.is_null() {
                    let h: f64 = hypot(f.vx.get(), f.vz.get()) + 1e-6;
                    let base: f64 = match kind { Spell::FIREBOLT => 7., Spell::SHADOW_BOLT => 11., _ => 6. };
                    self.harm(&f.by.get(), &who, if f.wind.get() { f.power.get() } else { base * f.power.get() }, f.vx.get() / h, f.vz.get() / h,
                        if f.wind.get() { 5. } else { 1.6 }, if f.wind.get() { 2. } else { 0.4 }, 0, f.wind.get());
                }
                self.impact(kind, [f.x.get(), f.y.get(), f.z.get()]);
            }
            self.flying.remove_at(i);
            return;
        }
        f.x.set(nx);
        f.y.set(ny);
        f.z.set(nz);
        let c: i32 = 0xff000000_u32 as i32 | f.s.get().color.get();
        // the blade of wind is a picture, drawn in draw()
        if f.wind.get() { return; }
        let kind: Spell = f.s.get();
        // the fireball is drawn in draw(); like the other bolts it only sheds sparks here
        if kind == Spell::ICE_LANCE {
            if self.g.rnd.next_double() < dt * 24. { self.snow(f.x.get(), f.y.get(), f.z.get(), 0.1, 1); }
        } else if self.g.rnd.next_double() < dt * 40. {
            let n: f64 = f.size.get();
            self.g.fx.add(Fx::SPARK, f.x.get() + self.g.rnd.next_gaussian() * n * 0.4, f.y.get() + self.g.rnd.next_gaussian() * n * 0.4,
                f.z.get() + self.g.rnd.next_gaussian() * n * 0.4, f.vx.get() * 0.06, f.vy.get() * 0.06 + 0.4, f.vz.get() * 0.06, 0.07, 0.4, c, 5.,
                if kind == Spell::FIREBOLT { -0.8 } else { 0.4 }, 1.5);
        }
        self.g.light(f.x.get(), f.y.get(), f.z.get(), (f.s.get().color.get() >> 16 & 255) as f64 / 75., (f.s.get().color.get() >> 8 & 255) as f64 / 75.,
            (f.s.get().color.get() & 255) as f64 / 75., (if f.s.get() == Spell::FIREBALL { 15 } else { 9 }) as f64);
    }
    /// Where a bolt ends.
    fn impact(&self, kind: Spell, p: [f64; 3]) {
        match kind {
            Spell::FIREBOLT => {
                self.face("fire_burst", p, 0.4, 1.8, -1, 0.35);
                self.vfx.card(Card::new("fire_embers", Stand::Upright, [p[0], p[1] + 0.25, p[2]]).size(0.6, 1.1).vel(0., 0.6, 0.).life(0.8).after(0.08));
                self.vfx.lamp(p, [4., 2., 0.6], 8., 0.35);
                self.g.fx.burst(Fx::SPARK, 10, p[0], p[1], p[2], 0.1, 4., 0.06, 0.5, 0xffff8a28_u32 as i32, 5., 6.);
                Vfx::sound(&self.g, p, &[("spell_fire", 0.45, 1.8, 0.), ("spell_boom", 0.3, 1.9, 0.), ("fire", 0.35, 1.2, 0.08)]);
            }
            Spell::SHADOW_BOLT => {
                self.face("void_burst", p, 0.5, 2.4, -1, 0.5);
                self.face("lightning_orb white", p, 1.4, 0.2, 0xffe456d6_u32 as i32, 0.25);
                self.vfx.lamp(p, [2.4, 0.8, 4.], 9., 0.4);
                Vfx::sound(&self.g, p, &[("spell_blink", 0.6, 0.75, 0.), ("thud", 0.6, 0.6, 0.), ("hiss", 0.35, 0.55, 0.1)]);
            }
            Spell::BOLT => {
                self.face("lightning_orb", p, 0.4, 1.5, -1, 0.28);
                self.vfx.lamp(p, [1.6, 2.6, 4.], 8., 0.25);
                Vfx::sound(&self.g, p, &[("hit", 0.6, 1.5, 0.), ("spell_bolt", 0.3, 1.8, 0.)]);
            }
            Spell::ICE_LANCE => self.shatter(p, 0.9),
            _ => {
                self.g.fx.burst(Fx::STAR, 12, p[0], p[1], p[2], 0.1, 3., 0.14, 0.35, 0xff000000_u32 as i32 | kind.color.get(), 6., 0.);
                self.sound(&s!("hit"), p[0], p[1], p[2], 0.7, 1.5);
            }
        }
    }
    pub fn burst(&self, f: &Ref<Fly>) {
        self.bloom([f.x.get(), f.y.get() + 0.3, f.z.get()], 3.);
        self.around(&f.by.get(), f.x.get(), f.y.get(), f.z.get(), 3.6, 13. * f.power.get(), 7., Spell::FIREBALL);
        self.g.shake(0.22 * max(0., 1. - f.by.peek().dist(&self.g.player.peek().a) / 40.));
    }
    pub fn snow(&self, x: f64, y: f64, z: f64, radius: f64, count: i32) {
        {
            let mut i: i32 = 0;
            while i < count && self.flakes.size() < 120 {
                let a: f64 = self.g.rnd.next_double() * 6.28;
                let d: f64 = radius * self.g.rnd.next_double().sqrt();
                let px: f64 = x + a.cos() * d;
                let pz: f64 = z + a.sin() * d;
                self.flakes.add(arr![px, y + 0.3 + self.g.rnd.next_double() * 1.3, pz, 0.85, a]);
                self.g.fx.add(Fx::PUFF, px, y + 0.15, pz, 0., 0.45, 0., 0.56, 1., 0x86ceefff_u32 as i32, 0.65, 0., 1.);
                i += 1;
            }
        }
    }
    pub fn shock(&self, o: &Ref<Actor>) {
        o.set_stun(max(o.stun(), 0.65));
        for n in 0..4 {
            self.g.later(0.09 * n as f64, &{
                let o = o.clone();
                let this = me(self);
                fun!(move || {
                    if o.dead() { return; }
                    let x: f64 = o.m.x();
                    let y: f64 = o.m.y();
                    let z: f64 = o.m.z();
                    let w: f64 = o.m.w();
                    this.bolt(x - w, y + 0.2, z, x + w, y + o.m.h(), z, 0xff75baff_u32 as i32);
                    this.bolt(x, y + o.m.h() * 0.8, z - w, x, y + 0.25, z + w, 0xffc4aaff_u32 as i32);
                })
            });
        }
    }
    pub fn draw(&self, dt: f64) {
        for i in (0..=self.flakes.size() - 1).rev() {
            let f: Arr<f64> = self.flakes.get(i);
            if f.put(3, f[3] - dt) <= 0. {
                self.flakes.remove_at(i);
                continue;
            }
            let y: f64 = f[1] + f[3] * 0.7;
            let r: f64 = min(0.12, f[3] * 0.5);
            for j in 0..6 {
                let a: f64 = f[4] + j as f64 * PI / 3. + f[3];
                let v: f64 = r * a.cos();
                self.g.beam(f[0], y, f[2], f[0] + v * self.g.cam.yaw.get().cos(), y + r * a.sin(), f[2] + v * self.g.cam.yaw.get().sin(), 0.014,
                    0xffddfaff_u32 as i32, 2.);
            }
        }
        self.vfx.draw(&self.g);
        self.works_draw();
        self.flying_draw();
        let t: f64 = self.g.clock.get();
        let card = |name: &'static str, stand: Stand, at: [f64; 3], size: f64, col: i32, turn: f64| {
            Vfx::show(&self.g, &Card::new(name, stand, at).size(size, size).color(col).turn(turn, 0.).fade(0., 1.));
        };
        if self.wisp.get() > 0. {
            let p = [self.wx.get(), self.wy.get(), self.wz.get()];
            card("lightning_orb white", Stand::Face, p, 0.44 + (t * 5.).sin() * 0.04, 0xffffe6a8_u32 as i32, t * 2.);
            card("arcane_circle", Stand::Face, p, 0.5, 0x709048ff_u32 as i32, -t * 1.4);
        }
        // the falling meteors, each with its tail of embers
        for s in self.stars.iter() {
            if s.wait.get() >= 0.7 { continue; }
            let h: f64 = max(0., s.wait.get()) * 60.;
            let p = [s.x.get() + h * 0.35, s.y.get() + h + 0.5, s.z.get() + h * 0.2];
            let tail = [p[0] + 2.2, p[1] + 6.2, p[2] + 1.25];
            Vfx::show(&self.g, &Card::new("fire_plume", Stand::Column, tail).to(p).size(1.3, 1.3).fade(0., 1.).glow(1.8));
            card("fire_orb", Stand::Face, p, 2.2, -1, t * 2.);
        }
    }
    /// The bolts on their way.
    fn flying_draw(&self) {
        let t: f64 = self.g.clock.get();
        for f in self.flying.iter() {
            let p = [f.x.get(), f.y.get(), f.z.get()];
            let v = [f.vx.get(), f.vy.get(), f.vz.get()];
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(0.1);
            let d = [v[0] / l, v[1] / l, v[2] / l];
            let back = |k: f64| [p[0] - d[0] * k, p[1] - d[1] * k, p[2] - d[2] * k];
            let card = |name: &'static str, size: f64, col: i32, turn: f64| {
                Vfx::show(&self.g, &Card::new(name, Stand::Face, p).size(size, size).color(col).turn(turn, 0.).fade(0., 1.).glow(1.6));
            };
            let tail = |name: &'static str, stand: Stand, long: f64, size: f64, col: i32| {
                Vfx::show(&self.g, &Card::new(name, stand, back(long)).to(p).size(size, size).color(col).turn(-t * 4., 0.).fade(0., 1.));
            };
            let puffs = |size: f64, turn: f64| {
                for i in 1..4 {
                    let q = 1. - i as f64 * 0.24;
                    Vfx::show(&self.g, &Card::new("fire_burst", Stand::Face, back(i as f64 * size * 0.55)).size(size * q, size * q).play(0.34 + i as f64 * 0.14)
                        .color(((170. * q) as i32) << 24 | 0xffa060).turn(turn + i as f64 * 2., 0.).fade(0., 1.).glow(1.2));
                }
            };
            if f.wind.get() {
                let k = (f.life.get() / 0.3).min(1.);
                let h = hypot(d[0], d[2]).max(0.1);
                self.g.fx.card(&s!("wind_slash"), p, [d[2] / h * 1.5, 0., -d[0] / h * 1.5], [d[0] / h * 0.95, 0., d[2] / h * 0.95],
                    (((235. * k) as i32) << 24) | 0xe6f6ee, 1.2, 0., 1., 0.48);
                continue;
            }
            match f.s.get() {
                Spell::FIREBALL => {
                    puffs(0.8, t * 5.);
                    card("fire_orb", 1.15, -1, t * 3.);
                    card("fire_orb", 0.55, 0xffffe6b0_u32 as i32, -t * 5.);
                }
                Spell::FIREBOLT => {
                    puffs(0.4, t * 8.);
                    card("fire_orb", 0.52, -1, t * 5.);
                }
                Spell::BOLT => card("lightning_orb", 0.55, -1, t * 13.),
                Spell::SHADOW_BOLT => {
                    tail("lightning_arc white", Stand::Beam, 1.4, 0.35, 0xb09048ff_u32 as i32);
                    card("lightning_orb white", 0.85, 0xff9048ff_u32 as i32, t * 9.);
                    card("void_burst", 0.6, -1, -t * 6.);
                }
                Spell::ICE_LANCE => {
                    tail("wind_ribbon", Stand::Beam, 2.2, 0.45, 0xb096d4ff_u32 as i32);
                    Vfx::show(&self.g, &Card::new("ice_shatter", Stand::Face, p).size(0.6, 0.6).turn(0.78, 0.).fade(0., 1.).glow(1.6).play(0.4));
                }
                _ => {}
            }
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Fly {
    pub s: Var<Spell>,
    pub by: Var<Ref<Actor>>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub vx: Var<f64>,
    pub vy: Var<f64>,
    pub vz: Var<f64>,
    pub life: Var<f64>,
    pub power: Var<f64>,
    pub size: Var<f64>,
    pub aim: Var<Ref<Actor>>,
    pub wind: Var<bool>,
    pub cut: Fin<Set<Ref<Actor>>>,
}
impl rt::Obj for Fly {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 296, name: "hp.Magic$Fly", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.by, to);
        rt::cycles::see(&self.aim, to);
        rt::cycles::see(&self.cut, to);
    }
}
#[allow(dead_code)]
impl Fly {
    pub fn new() -> Ref<Fly> {
        let it = Ref::<Fly>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.cut, Set::new()); }
}

#[derive(Default)]
#[repr(C)]
pub struct Star {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub wait: Var<f64>,
    pub power: Var<f64>,
    pub by: Var<Ref<Actor>>,
}
impl rt::Obj for Star {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 297, name: "hp.Magic$Star", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.by, to); }
}
#[allow(dead_code)]
impl Star {
    pub fn new() -> Ref<Star> {
        let it = Ref::<Star>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

